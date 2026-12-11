import Foundation

/// Lifecycle state reported by `colima list --json`.
enum ProfileStatus: String, Sendable, Equatable, Hashable, Decodable {
    case running = "Running"
    case stopped = "Stopped"
    case broken = "Broken"
    case unknown = "Unknown"

    init(from decoder: Decoder) throws {
        let container = try decoder.singleValueContainer()
        let raw = (try? container.decode(String.self)) ?? ""
        switch raw.trimmingCharacters(in: .whitespacesAndNewlines).lowercased() {
        case "running":
            self = .running
        case "stopped":
            self = .stopped
        case "broken":
            self = .broken
        default:
            self = .unknown
        }
    }
}

/// Represents a Colima VM profile returned by `colima list --json`.
struct ColimaProfile: Identifiable, Equatable, Hashable, Sendable, Decodable {
    var id: String { name }

    let name: String
    let status: ProfileStatus
    let arch: String?
    let cpus: Int?
    let memory: Int64?
    let disk: Int64?
    let runtime: String?
    let address: String?
    let kubernetes: Bool?

    private enum CodingKeys: String, CodingKey {
        case name
        case status
        case arch
        case cpus
        case cpu
        case memory
        case disk
        case runtime
        case address
        case kubernetes
    }

    init(
        name: String,
        status: ProfileStatus,
        arch: String? = nil,
        cpus: Int? = nil,
        memory: Int64? = nil,
        disk: Int64? = nil,
        runtime: String? = nil,
        address: String? = nil,
        kubernetes: Bool? = nil
    ) {
        self.name = name
        self.status = status
        self.arch = arch
        self.cpus = cpus
        self.memory = memory
        self.disk = disk
        self.runtime = runtime
        self.address = address
        self.kubernetes = kubernetes
    }

    init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        let decodedName = try container.decode(String.self, forKey: .name)
        let trimmedName = decodedName.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmedName.isEmpty else {
            throw DecodingError.dataCorruptedError(
                forKey: .name,
                in: container,
                debugDescription: "ColimaProfile name must not be empty."
            )
        }

        self.name = trimmedName
        self.status = (try? container.decodeIfPresent(ProfileStatus.self, forKey: .status)) ?? .unknown
        self.arch = try container.decodeIfPresent(String.self, forKey: .arch)
        // Colima `list` uses `cpus`, while `status` uses `cpu`. Support both defensively.
        if let cpus = try container.decodeIfPresent(Int.self, forKey: .cpus) {
            self.cpus = cpus
        } else {
            self.cpus = try container.decodeIfPresent(Int.self, forKey: .cpu)
        }
        self.memory = try container.decodeIfPresent(Int64.self, forKey: .memory)
        self.disk = try container.decodeIfPresent(Int64.self, forKey: .disk)
        self.runtime = try container.decodeIfPresent(String.self, forKey: .runtime)
        self.address = try container.decodeIfPresent(String.self, forKey: .address)
        self.kubernetes = try container.decodeIfPresent(Bool.self, forKey: .kubernetes)
    }

    var isRunning: Bool {
        status == .running
    }

    /// Docker context name used by Colima (`colima` for default, `colima-<profile>` otherwise).
    var dockerContextName: String {
        name == "default" ? "colima" : "colima-\(name)"
    }

    var formattedMemory: String? {
        guard let memory else { return nil }
        return memory.formatted(.byteCount(style: .binary))
    }

    var formattedDisk: String? {
        guard let disk else { return nil }
        return disk.formatted(.byteCount(style: .binary))
    }
}
