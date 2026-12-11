import Foundation

/// Lifecycle state of a container reported by Docker or nerdctl.
enum ContainerState: String, Sendable, Equatable, Hashable, Decodable {
    case running
    case exited
    case paused
    case created
    case restarting
    case removing
    case dead
    case unknown

    init(from decoder: Decoder) throws {
        let container = try decoder.singleValueContainer()
        let raw = (try? container.decode(String.self)) ?? ""
        self = ContainerState(rawValue: raw.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()) ?? .unknown
    }
}

/// Published host-to-container port mapping parsed from `Ports`.
struct PublishedPort: Identifiable, Equatable, Hashable, Sendable, Decodable {
    let id: String
    let hostIP: String?
    let hostPort: Int
    let containerPort: Int
    let proto: String

    init(
        id: String? = nil,
        hostIP: String? = nil,
        hostPort: Int,
        containerPort: Int,
        proto: String = "tcp"
    ) {
        let normalizedProto = proto.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        let effectiveProto = normalizedProto.isEmpty ? "tcp" : normalizedProto
        self.hostIP = hostIP
        self.hostPort = hostPort
        self.containerPort = containerPort
        self.proto = effectiveProto
        self.id = id ?? "\(hostIP ?? ""):\(hostPort)->\(containerPort)/\(effectiveProto)"
    }

    var browserURL: URL? {
        guard hostPort > 0 else { return nil }
        return URL(string: "http://localhost:\(hostPort)")
    }

    var label: String {
        if proto.isEmpty || proto.lowercased() == "tcp" {
            return "\(hostPort):\(containerPort)"
        }
        return "\(hostPort):\(containerPort)/\(proto)"
    }

    /// Parses Docker `Ports` strings such as `"0.0.0.0:8080->80/tcp, [::]:8080->80/tcp, 443/tcp"`.
    static func parse(from portsRaw: String) -> [PublishedPort] {
        guard !portsRaw.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else {
            return []
        }

        var results: [PublishedPort] = []
        var seenIDs: Set<String> = []

        for segment in portsRaw.split(separator: ",") {
            let trimmed = segment.trimmingCharacters(in: .whitespacesAndNewlines)
            guard let arrowRange = trimmed.range(of: "->") else {
                // Exposed but unpublished port (e.g. "80/tcp"); skip.
                continue
            }

            let hostSide = String(trimmed[..<arrowRange.lowerBound])
                .trimmingCharacters(in: .whitespacesAndNewlines)
            let containerSide = String(trimmed[arrowRange.upperBound...])
                .trimmingCharacters(in: .whitespacesAndNewlines)

            let containerParts = containerSide.split(separator: "/", maxSplits: 1).map(String.init)
            let containerPortString = containerParts.first ?? ""
            let proto = containerParts.count > 1 ? containerParts[1] : "tcp"

            guard let containerPort = Int(containerPortString), containerPort > 0 else {
                continue
            }

            let hostIP: String?
            let hostPortString: String
            if let colonIndex = hostSide.lastIndex(of: ":") {
                let rawIP = String(hostSide[..<colonIndex]).trimmingCharacters(in: .whitespacesAndNewlines)
                hostIP = (rawIP.isEmpty || rawIP == "*") ? nil : rawIP
                hostPortString = String(hostSide[hostSide.index(after: colonIndex)...])
                    .trimmingCharacters(in: .whitespacesAndNewlines)
            } else {
                hostIP = nil
                hostPortString = hostSide
            }

            guard let hostPort = Int(hostPortString), hostPort > 0 else {
                continue
            }

            let port = PublishedPort(
                hostIP: hostIP,
                hostPort: hostPort,
                containerPort: containerPort,
                proto: proto
            )
            if seenIDs.insert(port.id).inserted {
                results.append(port)
            }
        }

        return results
    }
}

/// Container summary decoded from `docker ps -a --format '{{json .}}'`.
struct Container: Identifiable, Equatable, Hashable, Sendable, Decodable {
    let id: String
    let names: String
    let image: String
    let state: ContainerState
    let status: String
    let portsRaw: String
    let publishedPorts: [PublishedPort]
    let labels: [String: String]
    let createdAt: String

    private enum CodingKeys: String, CodingKey {
        case id = "ID"
        case names = "Names"
        case image = "Image"
        case state = "State"
        case status = "Status"
        case ports = "Ports"
        case labels = "Labels"
        case createdAt = "CreatedAt"
    }

    init(
        id: String,
        names: String = "",
        image: String = "",
        state: ContainerState = .unknown,
        status: String = "",
        portsRaw: String = "",
        publishedPorts: [PublishedPort]? = nil,
        labels: [String: String] = [:],
        createdAt: String = ""
    ) {
        self.id = id
        self.names = names
        self.image = image
        self.state = state
        self.status = status
        self.portsRaw = portsRaw
        self.publishedPorts = publishedPorts ?? PublishedPort.parse(from: portsRaw)
        self.labels = labels
        self.createdAt = createdAt
    }

    init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        let rawID = (try? container.decode(String.self, forKey: .id)) ?? ""
        let trimmedID = rawID.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmedID.isEmpty else {
            throw DecodingError.dataCorruptedError(
                forKey: .id,
                in: container,
                debugDescription: "Container ID must not be empty."
            )
        }

        self.id = trimmedID
        self.names = (try? container.decodeIfPresent(String.self, forKey: .names)) ?? ""
        self.image = (try? container.decodeIfPresent(String.self, forKey: .image)) ?? ""
        self.state = (try? container.decodeIfPresent(ContainerState.self, forKey: .state)) ?? .unknown
        self.status = (try? container.decodeIfPresent(String.self, forKey: .status)) ?? ""
        let ports = (try? container.decodeIfPresent(String.self, forKey: .ports)) ?? ""
        self.portsRaw = ports
        self.publishedPorts = PublishedPort.parse(from: ports)
        self.labels = Self.decodeLabels(from: container)
        self.createdAt = (try? container.decodeIfPresent(String.self, forKey: .createdAt)) ?? ""
    }

    var displayName: String {
        let first = names.split(separator: ",").first.map(String.init) ?? names
        let trimmed = first.trimmingCharacters(in: .whitespacesAndNewlines)
        let withoutSlash = trimmed.hasPrefix("/") ? String(trimmed.dropFirst()) : trimmed
        return withoutSlash.isEmpty ? String(id.prefix(12)) : withoutSlash
    }

    var composeProject: String? {
        guard let project = labels["com.docker.compose.project"]?
            .trimmingCharacters(in: .whitespacesAndNewlines),
              !project.isEmpty else {
            return nil
        }
        return project
    }

    var isRunning: Bool {
        state == .running
    }

    var isPaused: Bool {
        state == .paused
    }

    /// Docker outputs `Labels` as a comma-separated `"k=v,..."` string, whereas nerdctl or
    /// custom encoders may emit a JSON object. Support both defensively.
    private static func decodeLabels(from container: KeyedDecodingContainer<CodingKeys>) -> [String: String] {
        if let dict = try? container.decodeIfPresent([String: String].self, forKey: .labels) {
            return dict
        }
        if let rawString = try? container.decodeIfPresent(String.self, forKey: .labels) {
            return parseCommaSeparatedLabels(rawString)
        }
        return [:]
    }

    private static func parseCommaSeparatedLabels(_ raw: String) -> [String: String] {
        guard !raw.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else {
            return [:]
        }
        var result: [String: String] = [:]
        for pair in raw.split(separator: ",") {
            let parts = pair.split(separator: "=", maxSplits: 1)
            guard parts.count == 2 else { continue }
            let key = String(parts[0]).trimmingCharacters(in: .whitespacesAndNewlines)
            let value = String(parts[1])
            if !key.isEmpty {
                result[key] = value
            }
        }
        return result
    }
}

/// Live resource snapshot decoded from `docker stats --no-stream --format '{{json .}}'`.
struct ContainerStats: Identifiable, Equatable, Sendable, Decodable {
    var id: String { containerID }

    let containerID: String
    let name: String
    let cpuPercent: Double
    let memUsageBytes: Int64
    let memLimitBytes: Int64
    let memUsageRaw: String
    let memPercent: Double
    let netIO: String
    let blockIO: String
    let pids: String
    let timestamp: Date

    private enum CodingKeys: String, CodingKey {
        case id = "ID"
        case container = "Container"
        case name = "Name"
        case cpuPerc = "CPUPerc"
        case memUsage = "MemUsage"
        case memPerc = "MemPerc"
        case netIO = "NetIO"
        case blockIO = "BlockIO"
        case pids = "PIDs"
        case timestamp
    }

    init(
        containerID: String,
        name: String,
        cpuPercent: Double,
        memUsageBytes: Int64,
        memLimitBytes: Int64,
        memUsageRaw: String,
        memPercent: Double,
        netIO: String,
        blockIO: String,
        pids: String,
        timestamp: Date = Date()
    ) {
        self.containerID = containerID
        self.name = name
        self.cpuPercent = cpuPercent
        self.memUsageBytes = memUsageBytes
        self.memLimitBytes = memLimitBytes
        self.memUsageRaw = memUsageRaw
        self.memPercent = memPercent
        self.netIO = netIO
        self.blockIO = blockIO
        self.pids = pids
        self.timestamp = timestamp
    }

    init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)

        let rawID = (try? container.decodeIfPresent(String.self, forKey: .id))
            ?? (try? container.decodeIfPresent(String.self, forKey: .container))
            ?? ""
        let trimmedID = rawID.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmedID.isEmpty else {
            throw DecodingError.dataCorruptedError(
                forKey: .id,
                in: container,
                debugDescription: "ContainerStats ID/Container must not be empty."
            )
        }

        self.containerID = trimmedID
        self.name = (try? container.decodeIfPresent(String.self, forKey: .name)) ?? ""
        let cpuRaw = (try? container.decodeIfPresent(String.self, forKey: .cpuPerc)) ?? ""
        self.cpuPercent = Self.parsePercent(cpuRaw)

        let memRaw = (try? container.decodeIfPresent(String.self, forKey: .memUsage)) ?? ""
        self.memUsageRaw = memRaw
        let (used, limit) = Self.parseMemoryUsage(memRaw)
        self.memUsageBytes = used
        self.memLimitBytes = limit

        let memPercRaw = (try? container.decodeIfPresent(String.self, forKey: .memPerc)) ?? ""
        self.memPercent = Self.parsePercent(memPercRaw)
        self.netIO = (try? container.decodeIfPresent(String.self, forKey: .netIO)) ?? ""
        self.blockIO = (try? container.decodeIfPresent(String.self, forKey: .blockIO)) ?? ""
        self.pids = (try? container.decodeIfPresent(String.self, forKey: .pids)) ?? ""
        self.timestamp = (try? container.decodeIfPresent(Date.self, forKey: .timestamp)) ?? Date()
    }

    private static func parsePercent(_ raw: String) -> Double {
        let cleaned = raw
            .trimmingCharacters(in: .whitespacesAndNewlines)
            .replacingOccurrences(of: "%", with: "")
        return Double(cleaned) ?? 0
    }

    private static func parseMemoryUsage(_ raw: String) -> (used: Int64, limit: Int64) {
        let parts = raw.split(separator: "/", maxSplits: 1).map {
            String($0).trimmingCharacters(in: .whitespacesAndNewlines)
        }
        guard parts.count == 2 else {
            return (0, 0)
        }
        return (
            ByteSizeParser.parseBytes(parts[0]) ?? 0,
            ByteSizeParser.parseBytes(parts[1]) ?? 0
        )
    }
}

/// Environment variable entry parsed from `docker inspect`.
struct ContainerEnvVar: Identifiable, Equatable, Sendable {
    let id: String
    let key: String
    let value: String

    init(id: String? = nil, key: String, value: String) {
        self.id = id ?? key
        self.key = key
        self.value = value
    }

    /// True when the key name suggests a credential, or the value embeds URL credentials (`scheme://user:pass@host`).
    var isSecret: Bool {
        let upper = key.uppercased()
        // PWD/OLDPWD are the shell's working directory, not passwords.
        let keyIsSecret = upper != "PWD" && upper != "OLDPWD"
            && ["PASS", "PWD", "SECRET", "TOKEN", "KEY", "CREDENTIAL", "AUTH"].contains { upper.contains($0) }
        return keyIsSecret
            || value.range(of: #"://[^/\s@:]*:[^/\s@]*@"#, options: .regularExpression) != nil
    }
}

/// Bind/volume mount entry parsed from `docker inspect`.
struct ContainerMount: Identifiable, Equatable, Sendable {
    let id: String
    let type: String
    let source: String
    let destination: String
    let readOnly: Bool

    init(
        id: String? = nil,
        type: String,
        source: String,
        destination: String,
        readOnly: Bool
    ) {
        self.id = id ?? "\(type):\(source)->\(destination)"
        self.type = type
        self.source = source
        self.destination = destination
        self.readOnly = readOnly
    }
}

/// Attached container network details parsed from `docker inspect`.
struct ContainerNetwork: Identifiable, Equatable, Sendable {
    let id: String
    let name: String
    let ipAddress: String
    let gateway: String

    init(
        id: String? = nil,
        name: String,
        ipAddress: String,
        gateway: String
    ) {
        self.id = id ?? name
        self.name = name
        self.ipAddress = ipAddress
        self.gateway = gateway
    }
}

/// Detailed container inspection metadata from `docker inspect <id>`.
struct ContainerInspectInfo: Equatable, Sendable {
    let id: String
    let name: String
    let image: String
    let created: String
    let env: [ContainerEnvVar]
    let mounts: [ContainerMount]
    let ports: [String]
    let networks: [ContainerNetwork]
    let labels: [String: String]

    static func parse(fromJSON json: String) throws -> ContainerInspectInfo {
        let trimmed = json.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else {
            throw CommandError.invalidOutput(detail: "Empty container inspect output.")
        }

        let data = Data(trimmed.utf8)
        let decoder = JSONDecoder()

        let rawObject: RawInspectContainer
        if trimmed.hasPrefix("[") {
            let list = try decoder.decode([RawInspectContainer].self, from: data)
            guard let first = list.first else {
                throw CommandError.invalidOutput(detail: "Container inspect array was empty.")
            }
            rawObject = first
        } else {
            rawObject = try decoder.decode(RawInspectContainer.self, from: data)
        }

        let rawID = rawObject.id ?? rawObject.capitalID ?? ""
        let trimmedID = rawID.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmedID.isEmpty else {
            throw CommandError.invalidOutput(detail: "Container inspect output missing Id.")
        }

        let rawName = rawObject.name ?? ""
        let cleanName = rawName.hasPrefix("/") ? String(rawName.dropFirst()) : rawName

        var seenEnvIDs: Set<String> = []
        let envVars: [ContainerEnvVar] = (rawObject.config?.env ?? []).enumerated().map { index, entry in
            let parts = entry.split(separator: "=", maxSplits: 1)
            let key = String(parts.first ?? "")
            let value = parts.count > 1 ? String(parts[1]) : ""
            let uniqueID = seenEnvIDs.insert(key).inserted ? key : "\(key)#\(index)"
            return ContainerEnvVar(id: uniqueID, key: key, value: value)
        }

        let mounts: [ContainerMount] = (rawObject.mounts ?? []).enumerated().map { index, mount in
            let type = mount.type ?? ""
            let source = mount.source ?? ""
            let destination = mount.destination ?? ""
            let readOnly: Bool
            if let rw = mount.rw {
                readOnly = !rw
            } else if let ro = mount.readOnly {
                readOnly = ro
            } else {
                readOnly = (mount.mode ?? "").split(separator: ",").contains("ro")
            }
            return ContainerMount(
                id: "\(index):\(type):\(source)->\(destination)",
                type: type,
                source: source,
                destination: destination,
                readOnly: readOnly
            )
        }

        var ports: [String] = []
        if let portMap = rawObject.networkSettings?.ports {
            for containerPort in portMap.keys.sorted() {
                if let bindings = portMap[containerPort], let entries = bindings, !entries.isEmpty {
                    for binding in entries {
                        let hostIP = binding.hostIp ?? "0.0.0.0"
                        let hostPort = binding.hostPort ?? ""
                        if hostPort.isEmpty {
                            ports.append(containerPort)
                        } else {
                            ports.append("\(hostIP):\(hostPort)->\(containerPort)")
                        }
                    }
                } else {
                    ports.append(containerPort)
                }
            }
        }

        var networks: [ContainerNetwork] = []
        if let networkMap = rawObject.networkSettings?.networks {
            for networkName in networkMap.keys.sorted() {
                let net = networkMap[networkName]
                let netID = (net?.networkID?.isEmpty == false) ? (net?.networkID ?? networkName) : networkName
                networks.append(
                    ContainerNetwork(
                        id: netID,
                        name: networkName,
                        ipAddress: net?.ipAddress ?? "",
                        gateway: net?.gateway ?? ""
                    )
                )
            }
        }

        return ContainerInspectInfo(
            id: trimmedID,
            name: cleanName,
            image: rawObject.config?.image ?? rawObject.image ?? "",
            created: rawObject.created ?? "",
            env: envVars,
            mounts: mounts,
            ports: ports,
            networks: networks,
            labels: rawObject.config?.labels ?? [:]
        )
    }

    private struct RawInspectContainer: Decodable {
        let id: String?
        let capitalID: String?
        let name: String?
        let image: String?
        let created: String?
        let config: RawConfig?
        let mounts: [RawMount]?
        let networkSettings: RawNetworkSettings?

        private enum CodingKeys: String, CodingKey {
            case id = "Id"
            case capitalID = "ID"
            case name = "Name"
            case image = "Image"
            case created = "Created"
            case config = "Config"
            case mounts = "Mounts"
            case networkSettings = "NetworkSettings"
        }
    }

    private struct RawConfig: Decodable {
        let image: String?
        let env: [String]?
        let labels: [String: String]?

        private enum CodingKeys: String, CodingKey {
            case image = "Image"
            case env = "Env"
            case labels = "Labels"
        }
    }

    private struct RawMount: Decodable {
        let type: String?
        let source: String?
        let destination: String?
        let rw: Bool?
        let readOnly: Bool?
        let mode: String?

        private enum CodingKeys: String, CodingKey {
            case type = "Type"
            case source = "Source"
            case destination = "Destination"
            case rw = "RW"
            case readOnly = "ReadOnly"
            case mode = "Mode"
        }
    }

    private struct RawNetworkSettings: Decodable {
        let ports: [String: [RawPortBinding]?]?
        let networks: [String: RawNetwork]?

        private enum CodingKeys: String, CodingKey {
            case ports = "Ports"
            case networks = "Networks"
        }
    }

    private struct RawPortBinding: Decodable {
        let hostIp: String?
        let hostPort: String?

        private enum CodingKeys: String, CodingKey {
            case hostIp = "HostIp"
            case hostPort = "HostPort"
        }
    }

    private struct RawNetwork: Decodable {
        let networkID: String?
        let ipAddress: String?
        let gateway: String?

        private enum CodingKeys: String, CodingKey {
            case networkID = "NetworkID"
            case ipAddress = "IPAddress"
            case gateway = "Gateway"
        }
    }
}

/// Restart policy options for `docker run --restart`.
enum RestartPolicy: String, CaseIterable, Identifiable, Sendable {
    case no
    case always
    case unlessStopped = "unless-stopped"
    case onFailure = "on-failure"

    var id: String { rawValue }
}

struct PortMappingEntry: Identifiable, Equatable, Sendable {
    let id: UUID
    var hostPort: String
    var containerPort: String

    init(id: UUID = UUID(), hostPort: String = "", containerPort: String = "") {
        self.id = id
        self.hostPort = hostPort
        self.containerPort = containerPort
    }
}

struct EnvVarEntry: Identifiable, Equatable, Sendable {
    let id: UUID
    var key: String
    var value: String

    init(id: UUID = UUID(), key: String = "", value: String = "") {
        self.id = id
        self.key = key
        self.value = value
    }
}

struct VolumeMountEntry: Identifiable, Equatable, Sendable {
    let id: UUID
    var hostPath: String
    var containerPath: String
    var readOnly: Bool

    init(id: UUID = UUID(), hostPath: String = "", containerPath: String = "", readOnly: Bool = false) {
        self.id = id
        self.hostPath = hostPath
        self.containerPath = containerPath
        self.readOnly = readOnly
    }
}

/// Form model and CLI argument builder for running a new container from an image.
struct RunContainerConfig: Equatable, Sendable {
    var image: String
    var name: String
    var portMappings: [PortMappingEntry]
    var envVars: [EnvVarEntry]
    var volumeMounts: [VolumeMountEntry]
    var restartPolicy: RestartPolicy
    var autoRemove: Bool
    var detached: Bool

    init(
        image: String = "",
        name: String = "",
        portMappings: [PortMappingEntry] = [],
        envVars: [EnvVarEntry] = [],
        volumeMounts: [VolumeMountEntry] = [],
        restartPolicy: RestartPolicy = .no,
        autoRemove: Bool = false,
        detached: Bool = true
    ) {
        self.image = image
        self.name = name
        self.portMappings = portMappings
        self.envVars = envVars
        self.volumeMounts = volumeMounts
        self.restartPolicy = restartPolicy
        self.autoRemove = autoRemove
        self.detached = detached
    }

    func validate() -> [String] {
        var errors: [String] = []
        let trimmedImage = image.trimmingCharacters(in: .whitespacesAndNewlines)
        if trimmedImage.isEmpty {
            errors.append("Image reference is required.")
        }

        let trimmedName = name.trimmingCharacters(in: .whitespacesAndNewlines)
        if !trimmedName.isEmpty {
            let namePattern = /^[a-zA-Z0-9][a-zA-Z0-9_.-]*$/
            if trimmedName.wholeMatch(of: namePattern) == nil {
                errors.append("Container name must start with a letter or digit and contain only letters, digits, '_', '.', or '-'.")
            }
        }

        for mapping in portMappings {
            let host = mapping.hostPort.trimmingCharacters(in: .whitespacesAndNewlines)
            let container = mapping.containerPort.trimmingCharacters(in: .whitespacesAndNewlines)
            if host.isEmpty && container.isEmpty {
                continue
            }
            guard let hostNum = Int(host), (1...65535).contains(hostNum),
                  let containerNum = Int(container), (1...65535).contains(containerNum) else {
                errors.append("Port mapping '\(host):\(container)' must use valid port numbers between 1 and 65535.")
                continue
            }
        }

        for env in envVars {
            let key = env.key.trimmingCharacters(in: .whitespacesAndNewlines)
            if key.isEmpty && env.value.isEmpty {
                continue
            }
            if key.isEmpty || key.contains("=") || key.contains(where: \.isWhitespace) {
                errors.append("Environment variable key '\(env.key)' must be non-empty and cannot contain '=' or whitespace.")
            }
        }

        for mount in volumeMounts {
            let host = mount.hostPath.trimmingCharacters(in: .whitespacesAndNewlines)
            let container = mount.containerPath.trimmingCharacters(in: .whitespacesAndNewlines)
            if host.isEmpty && container.isEmpty {
                continue
            }
            if host.isEmpty || container.isEmpty {
                errors.append("Volume mount requires both a host path and a container path.")
            }
        }

        if autoRemove && restartPolicy != .no {
            errors.append("Cannot enable auto-remove (--rm) together with a restart policy.")
        }

        return errors
    }

    func buildRunArguments() -> [String] {
        var args: [String] = ["run"]
        if detached {
            args.append("-d")
        }

        let trimmedName = name.trimmingCharacters(in: .whitespacesAndNewlines)
        if !trimmedName.isEmpty {
            args.append(contentsOf: ["--name", trimmedName])
        }

        for mapping in portMappings {
            let host = mapping.hostPort.trimmingCharacters(in: .whitespacesAndNewlines)
            let container = mapping.containerPort.trimmingCharacters(in: .whitespacesAndNewlines)
            guard !host.isEmpty, !container.isEmpty else { continue }
            args.append(contentsOf: ["-p", "\(host):\(container)"])
        }

        for env in envVars {
            let key = env.key.trimmingCharacters(in: .whitespacesAndNewlines)
            guard !key.isEmpty else { continue }
            args.append(contentsOf: ["-e", "\(key)=\(env.value)"])
        }

        for mount in volumeMounts {
            let host = mount.hostPath.trimmingCharacters(in: .whitespacesAndNewlines)
            let container = mount.containerPath.trimmingCharacters(in: .whitespacesAndNewlines)
            guard !host.isEmpty, !container.isEmpty else { continue }
            let spec = mount.readOnly ? "\(host):\(container):ro" : "\(host):\(container)"
            args.append(contentsOf: ["-v", spec])
        }

        if restartPolicy != .no {
            args.append(contentsOf: ["--restart", restartPolicy.rawValue])
        }

        if autoRemove {
            args.append("--rm")
        }

        args.append(image.trimmingCharacters(in: .whitespacesAndNewlines))
        return args
    }

    func commandPreview(context: String? = nil) -> String {
        var prefix = ["docker"]
        if let context = context?.trimmingCharacters(in: .whitespacesAndNewlines), !context.isEmpty {
            prefix.append(contentsOf: ["--context", context])
        }
        return (prefix + buildRunArguments())
            .map(Self.previewToken)
            .joined(separator: " ")
    }

    private static func previewToken(_ token: String) -> String {
        guard token.contains(where: { $0.isWhitespace || $0 == "'" || $0 == "\"" }) else {
            return token
        }
        let escaped = token.replacingOccurrences(of: "'", with: "'\\''")
        return "'\(escaped)'"
    }
}

/// Parses IEC/SI byte strings such as `"48.5MiB"`, `"7.77GiB"`, `"12.3MB"`, `"840B"`.
enum ByteSizeParser {
    private static let unitMultipliers: [(suffix: String, multiplier: Double)] = [
        ("tib", 1024 * 1024 * 1024 * 1024),
        ("gib", 1024 * 1024 * 1024),
        ("mib", 1024 * 1024),
        ("kib", 1024),
        ("tb", 1000 * 1000 * 1000 * 1000),
        ("gb", 1000 * 1000 * 1000),
        ("mb", 1000 * 1000),
        ("kb", 1000),
        ("b", 1),
    ]

    static func parseBytes(_ raw: String) -> Int64? {
        let trimmed = raw.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        guard !trimmed.isEmpty, trimmed != "--" else { return nil }

        for (suffix, multiplier) in unitMultipliers where trimmed.hasSuffix(suffix) {
            let numberPart = trimmed.dropLast(suffix.count).trimmingCharacters(in: .whitespacesAndNewlines)
            if let value = Double(numberPart), value >= 0 {
                return Int64((value * multiplier).rounded())
            }
            return nil
        }

        if let value = Double(trimmed), value >= 0 {
            return Int64(value.rounded())
        }
        return nil
    }
}
