import Foundation

/// Container image summary decoded from `docker images --format '{{json .}}'`.
struct DockerImage: Identifiable, Equatable, Hashable, Sendable, Decodable {
    let id: String
    let repository: String
    let tag: String
    let size: String
    let createdSince: String
    var inUse: Bool

    private enum CodingKeys: String, CodingKey {
        case id = "ID"
        case repository = "Repository"
        case tag = "Tag"
        case size = "Size"
        case createdSince = "CreatedSince"
        case inUse
    }

    init(
        id: String,
        repository: String,
        tag: String,
        size: String,
        createdSince: String,
        inUse: Bool = false
    ) {
        self.id = id
        self.repository = repository
        self.tag = tag
        self.size = size
        self.createdSince = createdSince
        self.inUse = inUse
    }

    init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        let rawID = (try? container.decode(String.self, forKey: .id)) ?? ""
        let trimmedID = rawID.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmedID.isEmpty else {
            throw DecodingError.dataCorruptedError(
                forKey: .id,
                in: container,
                debugDescription: "DockerImage ID must not be empty."
            )
        }

        self.id = trimmedID
        self.repository = (try? container.decodeIfPresent(String.self, forKey: .repository)) ?? "<none>"
        self.tag = (try? container.decodeIfPresent(String.self, forKey: .tag)) ?? "<none>"
        self.size = (try? container.decodeIfPresent(String.self, forKey: .size)) ?? ""
        self.createdSince = (try? container.decodeIfPresent(String.self, forKey: .createdSince)) ?? ""
        self.inUse = (try? container.decodeIfPresent(Bool.self, forKey: .inUse)) ?? false
    }

    var isDangling: Bool {
        repository == "<none>" && tag == "<none>"
    }

    var shortID: String {
        let stripped = id.hasPrefix("sha256:") ? String(id.dropFirst("sha256:".count)) : id
        return String(stripped.prefix(12))
    }

    /// What `rmi` should target: `repo:tag` only when both are real. A bare `repo` means `repo:latest`
    /// to the CLI, which may be a different image, and `rmi <id>` deletes every tag of the image.
    var removalReference: String {
        let hasTag = repository != "<none>" && !tag.isEmpty && tag != "<none>"
        return hasTag ? "\(repository):\(tag)" : id
    }

    var displayReference: String {
        if isDangling {
            return shortID
        }
        if tag.isEmpty || tag == "<none>" {
            return repository
        }
        return "\(repository):\(tag)"
    }

    /// Unique per list row: one image ID can appear once per tag.
    var rowKey: String { "\(displayReference)|\(id)" }
}

/// Layer history row decoded from `docker history <id> --format '{{json .}}'`.
/// Volume summary decoded from `volume ls --format '{{json .}}'` (docker and nerdctl share these keys).
struct DockerVolume: Identifiable, Equatable, Hashable, Sendable, Decodable {
    let name: String
    let driver: String
    /// Set by the engine, not decoded: true when a container (running or stopped) uses the volume.
    var inUse = false

    var id: String { name }

    private enum CodingKeys: String, CodingKey {
        case name = "Name"
        case driver = "Driver"
    }
}

struct ImageHistoryLayer: Identifiable, Equatable, Sendable, Decodable {
    let id: String
    let createdBy: String
    let createdSince: String
    let size: String
    let comment: String

    private enum CodingKeys: String, CodingKey {
        case id = "ID"
        case createdBy = "CreatedBy"
        case createdSince = "CreatedSince"
        case size = "Size"
        case comment = "Comment"
    }

    init(
        id: String,
        createdBy: String,
        createdSince: String,
        size: String,
        comment: String = ""
    ) {
        self.id = id
        self.createdBy = createdBy
        self.createdSince = createdSince
        self.size = size
        self.comment = comment
    }

    init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        self.id = (try? container.decodeIfPresent(String.self, forKey: .id)) ?? ""
        self.createdBy = (try? container.decodeIfPresent(String.self, forKey: .createdBy)) ?? ""
        self.createdSince = (try? container.decodeIfPresent(String.self, forKey: .createdSince)) ?? ""
        self.size = (try? container.decodeIfPresent(String.self, forKey: .size)) ?? ""
        self.comment = (try? container.decodeIfPresent(String.self, forKey: .comment)) ?? ""
    }
}

/// Detailed image inspection metadata from `docker image inspect <id>`.
struct ImageInspectInfo: Equatable, Sendable {
    let id: String
    let architecture: String
    let os: String
    let created: String
    let env: [String]
    let entrypoint: [String]
    let cmd: [String]
    let exposedPorts: [String]

    static func parse(fromJSON json: String) throws -> ImageInspectInfo {
        let trimmed = json.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else {
            throw CommandError.invalidOutput(detail: "Empty image inspect output.")
        }

        let data = Data(trimmed.utf8)
        let decoder = JSONDecoder()

        let raw: RawInspectImage
        if trimmed.hasPrefix("[") {
            let list = try decoder.decode([RawInspectImage].self, from: data)
            guard let first = list.first else {
                throw CommandError.invalidOutput(detail: "Image inspect array was empty.")
            }
            raw = first
        } else {
            raw = try decoder.decode(RawInspectImage.self, from: data)
        }

        let rawID = (raw.id ?? raw.capitalID ?? "").trimmingCharacters(in: .whitespacesAndNewlines)
        guard !rawID.isEmpty else {
            throw CommandError.invalidOutput(detail: "Image inspect output missing Id.")
        }

        let exposedPorts = raw.config?.exposedPorts?.keys.sorted() ?? []

        return ImageInspectInfo(
            id: rawID,
            architecture: raw.architecture ?? "",
            os: raw.os ?? "",
            created: raw.created ?? "",
            env: raw.config?.env ?? [],
            entrypoint: raw.config?.entrypoint ?? [],
            cmd: raw.config?.cmd ?? [],
            exposedPorts: exposedPorts
        )
    }

    private struct RawInspectImage: Decodable {
        let id: String?
        let capitalID: String?
        let architecture: String?
        let os: String?
        let created: String?
        let config: RawImageConfig?

        private enum CodingKeys: String, CodingKey {
            case id = "Id"
            case capitalID = "ID"
            case architecture = "Architecture"
            case os = "Os"
            case created = "Created"
            case config = "Config"
        }
    }

    private struct RawImageConfig: Decodable {
        let env: [String]?
        let entrypoint: [String]?
        let cmd: [String]?
        let exposedPorts: [String: EmptyObject]?

        private enum CodingKeys: String, CodingKey {
            case env = "Env"
            case entrypoint = "Entrypoint"
            case cmd = "Cmd"
            case exposedPorts = "ExposedPorts"
        }
    }

    private struct EmptyObject: Decodable {}
}

/// Disk usage summary row decoded from `docker system df --format '{{json .}}'`.
struct SystemDiskUsage: Identifiable, Equatable, Sendable, Decodable {
    var id: String { type }

    let type: String
    let totalCount: String
    let active: String
    let size: String
    let reclaimable: String

    private enum CodingKeys: String, CodingKey {
        case type = "Type"
        case totalCount = "TotalCount"
        case active = "Active"
        case size = "Size"
        case reclaimable = "Reclaimable"
    }

    init(
        type: String,
        totalCount: String,
        active: String,
        size: String,
        reclaimable: String
    ) {
        self.type = type
        self.totalCount = totalCount
        self.active = active
        self.size = size
        self.reclaimable = reclaimable
    }

    init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        let rawType = (try? container.decode(String.self, forKey: .type)) ?? ""
        let trimmedType = rawType.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmedType.isEmpty else {
            throw DecodingError.dataCorruptedError(
                forKey: .type,
                in: container,
                debugDescription: "SystemDiskUsage Type must not be empty."
            )
        }

        self.type = trimmedType
        self.totalCount = Self.decodeStringOrInt(from: container, forKey: .totalCount)
        self.active = Self.decodeStringOrInt(from: container, forKey: .active)
        self.size = (try? container.decodeIfPresent(String.self, forKey: .size)) ?? ""
        self.reclaimable = (try? container.decodeIfPresent(String.self, forKey: .reclaimable)) ?? ""
    }

    private static func decodeStringOrInt(
        from container: KeyedDecodingContainer<CodingKeys>,
        forKey key: CodingKeys
    ) -> String {
        if let stringValue = try? container.decodeIfPresent(String.self, forKey: key) {
            return stringValue
        }
        if let intValue = try? container.decodeIfPresent(Int.self, forKey: key) {
            return String(intValue)
        }
        return "0"
    }
}

/// Per-layer pull state parsed from `docker pull` output.
struct LayerProgress: Equatable, Sendable {
    let layerID: String
    var status: String
    var currentBytes: Int64?
    var totalBytes: Int64?
    var isComplete: Bool

    init(
        layerID: String,
        status: String,
        currentBytes: Int64? = nil,
        totalBytes: Int64? = nil,
        isComplete: Bool = false
    ) {
        self.layerID = layerID
        self.status = status
        self.currentBytes = currentBytes
        self.totalBytes = totalBytes
        self.isComplete = isComplete
    }

    /// Computes a monotonically advancing fraction in `0.0...1.0` for this layer.
    fileprivate var fraction: Double {
        if isComplete {
            return 1.0
        }
        let lowerStatus = status.lowercased()
        if lowerStatus.hasPrefix("extracting") {
            if let current = currentBytes, let total = totalBytes, total > 0 {
                let ratio = min(1.0, max(0.0, Double(current) / Double(total)))
                return 0.85 + 0.14 * ratio
            }
            return 0.85
        }
        if lowerStatus.hasPrefix("download complete") {
            return 0.85
        }
        if lowerStatus.hasPrefix("verifying checksum") {
            return 0.80
        }
        if lowerStatus.hasPrefix("downloading") {
            if let current = currentBytes, let total = totalBytes, total > 0 {
                let ratio = min(1.0, max(0.0, Double(current) / Double(total)))
                return 0.80 * ratio
            }
            return 0.05
        }
        return 0.0
    }
}

/// Aggregated pull progress across all layers in a `docker pull` stream.
struct PullProgress: Equatable, Sendable {
    var layers: [String: LayerProgress]
    var lastLine: String

    init(layers: [String: LayerProgress] = [:], lastLine: String = "") {
        self.layers = layers
        self.lastLine = lastLine
    }

    var overallFraction: Double? {
        guard !layers.isEmpty else { return nil }
        let sum = layers.values.reduce(0.0) { $0 + $1.fraction }
        return min(1.0, max(0.0, sum / Double(layers.count)))
    }

    mutating func ingest(line rawLine: String) {
        let stripped = Self.stripANSISequences(rawLine)
            .trimmingCharacters(in: .whitespacesAndNewlines)
        guard !stripped.isEmpty else { return }
        lastLine = stripped

        guard let colonRange = stripped.range(of: ": ") else {
            return
        }

        let candidateID = String(stripped[..<colonRange.lowerBound])
            .trimmingCharacters(in: .whitespacesAndNewlines)
        let detail = String(stripped[colonRange.upperBound...])
            .trimmingCharacters(in: .whitespacesAndNewlines)

        guard Self.isLayerIdentifier(candidateID, detail: detail) else {
            return
        }

        var layer = layers[candidateID] ?? LayerProgress(layerID: candidateID, status: "")

        if detail.hasPrefix("Downloading") {
            layer.status = "Downloading"
            layer.isComplete = false
            if let (current, total) = Self.parseByteRatio(from: detail) {
                layer.currentBytes = current
                layer.totalBytes = total
            }
        } else if detail.hasPrefix("Extracting") {
            layer.status = "Extracting"
            layer.isComplete = false
            if let (current, total) = Self.parseByteRatio(from: detail) {
                layer.currentBytes = current
                layer.totalBytes = total
            }
        } else if detail == "Pull complete" {
            layer.status = "Pull complete"
            layer.isComplete = true
            if let total = layer.totalBytes {
                layer.currentBytes = total
            }
        } else if detail == "Already exists" {
            layer.status = "Already exists"
            layer.isComplete = true
        } else if detail == "Download complete" {
            layer.status = "Download complete"
            if let total = layer.totalBytes {
                layer.currentBytes = total
            }
        } else if detail == "Verifying Checksum" {
            layer.status = "Verifying Checksum"
        } else if detail == "Pulling fs layer" || detail == "Waiting" {
            layer.status = detail
            layer.isComplete = false
        } else {
            return
        }

        layers[candidateID] = layer
    }

    private static func isLayerIdentifier(_ prefix: String, detail: String) -> Bool {
        guard !prefix.isEmpty, !prefix.contains(where: \.isWhitespace) else {
            return false
        }
        let ignoredPrefixes: Set<String> = ["Digest", "Status", "Error", "WARNING"]
        if ignoredPrefixes.contains(prefix) || detail.hasPrefix("Pulling from") {
            return false
        }
        return true
    }

    /// Parses `"12.3MB/45.6MB"` from progress lines like `"Downloading [==>   ] 12.3MB/45.6MB"`.
    private static func parseByteRatio(from detail: String) -> (Int64, Int64)? {
        // Prefer the substring after ']' if a progress bar is present.
        let searchRegion: Substring
        if let closeBracket = detail.lastIndex(of: "]") {
            searchRegion = detail[detail.index(after: closeBracket)...]
        } else {
            searchRegion = detail[...]
        }

        let trimmed = searchRegion.trimmingCharacters(in: .whitespacesAndNewlines)
        guard let slashIndex = trimmed.firstIndex(of: "/") else {
            return nil
        }

        let currentPart = String(trimmed[..<slashIndex]).trimmingCharacters(in: .whitespacesAndNewlines)
        let totalPart = String(trimmed[trimmed.index(after: slashIndex)...])
            .trimmingCharacters(in: .whitespacesAndNewlines)
            .split(whereSeparator: \.isWhitespace)
            .first
            .map(String.init) ?? ""

        guard let currentBytes = ByteSizeParser.parseBytes(currentPart),
              let totalBytes = ByteSizeParser.parseBytes(totalPart),
              totalBytes > 0 else {
            return nil
        }
        return (currentBytes, totalBytes)
    }

    private static func stripANSISequences(_ text: String) -> String {
        text.replacingOccurrences(of: #"\u{001B}\[[0-9;]*[A-Za-z]"#, with: "", options: .regularExpression)
    }
}

/// Validates image references in `repo[:tag]` format for `docker tag`.
enum ImageTagValidator {
    static func isValid(_ reference: String) -> Bool {
        guard !reference.isEmpty,
              !reference.contains(where: \.isWhitespace) else {
            return false
        }

        // Only a colon after the final '/' introduces a tag; colons before '/' belong to registry ports.
        let lastSlash = reference.lastIndex(of: "/")
        let searchStart = lastSlash.map { reference.index(after: $0) } ?? reference.startIndex
        let suffix = reference[searchStart...]

        let repoPart: Substring
        let tagPart: Substring?

        if let colonIndex = suffix.firstIndex(of: ":") {
            let afterColon = suffix[suffix.index(after: colonIndex)...]
            if afterColon.contains(":") {
                return false
            }
            repoPart = reference[..<colonIndex]
            tagPart = afterColon
        } else {
            repoPart = reference[...]
            tagPart = nil
        }

        guard isValidRepository(repoPart) else {
            return false
        }

        if let tagPart {
            return isValidTag(tagPart)
        }
        return true
    }

    private static func isValidRepository(_ repo: Substring) -> Bool {
        guard !repo.isEmpty else { return false }
        let components = repo.split(separator: "/", omittingEmptySubsequences: false)
        guard !components.contains(where: \.isEmpty) else { return false }

        let pathPattern = /^[a-z0-9]+(?:(?:[._]|__|[-]+)[a-z0-9]+)*$/
        let registryPattern = /^[a-zA-Z0-9-]+(?:\.[a-zA-Z0-9-]+)*(?::[0-9]+)?$/

        let startIndex: Int
        if components.count > 1,
           let first = components.first,
           first == "localhost" || first.contains(".") || first.contains(":") {
            guard first.wholeMatch(of: registryPattern) != nil else {
                return false
            }
            startIndex = 1
        } else {
            startIndex = 0
        }

        guard startIndex < components.count else {
            return false
        }

        for component in components[startIndex...] {
            if component.wholeMatch(of: pathPattern) == nil {
                return false
            }
        }
        return true
    }

    private static func isValidTag(_ tag: Substring) -> Bool {
        let tagPattern = /^[A-Za-z0-9_][A-Za-z0-9_.-]{0,127}$/
        return tag.wholeMatch(of: tagPattern) != nil
    }
}
