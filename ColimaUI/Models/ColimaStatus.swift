import Foundation

/// Detailed runtime status returned by `colima status -p <profile> --json`.
struct ColimaStatus: Equatable, Sendable, Decodable {
    let displayName: String?
    let driver: String?
    let arch: String?
    let runtime: String?
    let mountType: String?
    let dockerSocket: String?
    let containerdSocket: String?
    let kubernetes: Bool?
    let cpu: Int?
    let memory: Int64?
    let disk: Int64?
    let address: String?

    private enum CodingKeys: String, CodingKey {
        case displayName = "display_name"
        case driver
        case arch
        case runtime
        case mountType = "mount_type"
        case dockerSocket = "docker_socket"
        case containerdSocket = "containerd_socket"
        case kubernetes
        case cpu
        case cpus
        case memory
        case disk
        case address
        case ipAddress = "ip_address"
    }

    init(
        displayName: String? = nil,
        driver: String? = nil,
        arch: String? = nil,
        runtime: String? = nil,
        mountType: String? = nil,
        dockerSocket: String? = nil,
        containerdSocket: String? = nil,
        kubernetes: Bool? = nil,
        cpu: Int? = nil,
        memory: Int64? = nil,
        disk: Int64? = nil,
        address: String? = nil
    ) {
        self.displayName = displayName
        self.driver = driver
        self.arch = arch
        self.runtime = runtime
        self.mountType = mountType
        self.dockerSocket = dockerSocket
        self.containerdSocket = containerdSocket
        self.kubernetes = kubernetes
        self.cpu = cpu
        self.memory = memory
        self.disk = disk
        self.address = address
    }

    init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        self.displayName = try container.decodeIfPresent(String.self, forKey: .displayName)
        self.driver = try container.decodeIfPresent(String.self, forKey: .driver)
        self.arch = try container.decodeIfPresent(String.self, forKey: .arch)
        self.runtime = try container.decodeIfPresent(String.self, forKey: .runtime)
        self.mountType = try container.decodeIfPresent(String.self, forKey: .mountType)
        self.dockerSocket = try container.decodeIfPresent(String.self, forKey: .dockerSocket)
        self.containerdSocket = try container.decodeIfPresent(String.self, forKey: .containerdSocket)
        self.kubernetes = try container.decodeIfPresent(Bool.self, forKey: .kubernetes)
        if let cpu = try container.decodeIfPresent(Int.self, forKey: .cpu) {
            self.cpu = cpu
        } else {
            self.cpu = try container.decodeIfPresent(Int.self, forKey: .cpus)
        }
        self.memory = try container.decodeIfPresent(Int64.self, forKey: .memory)
        self.disk = try container.decodeIfPresent(Int64.self, forKey: .disk)
        if let addr = try container.decodeIfPresent(String.self, forKey: .address) {
            self.address = addr
        } else {
            self.address = try container.decodeIfPresent(String.self, forKey: .ipAddress)
        }
    }
}
