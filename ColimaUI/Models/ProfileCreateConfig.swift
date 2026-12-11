import Foundation

enum ContainerRuntime: String, CaseIterable, Identifiable, Sendable {
    case docker
    case containerd

    var id: String { rawValue }
    var displayName: String { rawValue }
}

enum VMType: String, CaseIterable, Identifiable, Sendable {
    case vz
    case qemu

    var id: String { rawValue }
    var displayName: String {
        switch self {
        case .vz: "macOS Virtualization (vz)"
        case .qemu: "QEMU"
        }
    }
}

enum VMArchitecture: String, CaseIterable, Identifiable, Sendable {
    case aarch64
    case x86_64

    var id: String { rawValue }
}

/// Host hardware limits used to validate new Colima profile creation.
struct HostCapabilities: Equatable, Sendable {
    let cpuCount: Int
    let memoryGB: Int
    let isAppleSilicon: Bool

    static var current: HostCapabilities {
        let cpus = max(1, ProcessInfo.processInfo.processorCount)
        let bytes = ProcessInfo.processInfo.physicalMemory
        let gb = max(2, Int(bytes / (1024 * 1024 * 1024)))
        #if arch(arm64)
        let appleSilicon = true
        #else
        let appleSilicon = false
        #endif
        return HostCapabilities(cpuCount: cpus, memoryGB: gb, isAppleSilicon: appleSilicon)
    }
}

enum ProfileValidationError: Error, LocalizedError, Equatable, Sendable {
    case emptyName
    case invalidNameFormat
    case duplicateName(String)
    case invalidCPU(min: Int, max: Int)
    case invalidMemory(min: Int, max: Int)
    case invalidDisk(min: Int)
    case rosettaRequiresVZ
    case rosettaRequiresAppleSilicon

    var errorDescription: String? {
        switch self {
        case .emptyName:
            return "Profile name cannot be empty."
        case .invalidNameFormat:
            return "Profile name must start with a lowercase letter or digit and contain only lowercase letters, digits, or hyphens."
        case .duplicateName(let name):
            return "A profile named '\(name)' already exists."
        case .invalidCPU(let min, let max):
            return "CPU count must be between \(min) and \(max)."
        case .invalidMemory(let min, let max):
            return "Memory must be between \(min) GB and \(max) GB."
        case .invalidDisk(let min):
            return "Disk size must be at least \(min) GB."
        case .rosettaRequiresVZ:
            return "Rosetta requires the macOS Virtualization (vz) VM type."
        case .rosettaRequiresAppleSilicon:
            return "Rosetta is only supported on Apple Silicon Macs."
        }
    }
}

/// Configuration for creating and starting a new Colima profile.
struct ProfileCreateConfig: Equatable, Sendable {
    var name: String
    var runtime: ContainerRuntime
    var vmType: VMType
    var arch: VMArchitecture
    var cpu: Int
    var memoryGB: Int
    var diskGB: Int
    var kubernetes: Bool
    var rosetta: Bool
    var networkAddress: Bool

    static let minimumDiskGB = 10

    init(
        name: String = "",
        runtime: ContainerRuntime = .docker,
        vmType: VMType = .vz,
        arch: VMArchitecture = .aarch64,
        cpu: Int = 2,
        memoryGB: Int = 4,
        diskGB: Int = 60,
        kubernetes: Bool = false,
        rosetta: Bool = false,
        networkAddress: Bool = false
    ) {
        self.name = name
        self.runtime = runtime
        self.vmType = vmType
        self.arch = arch
        self.cpu = cpu
        self.memoryGB = memoryGB
        self.diskGB = diskGB
        self.kubernetes = kubernetes
        self.rosetta = rosetta
        self.networkAddress = networkAddress
    }

    func validate(
        existingNames: Set<String>,
        host: HostCapabilities = .current
    ) -> [ProfileValidationError] {
        var errors: [ProfileValidationError] = []
        let namePattern = /^[a-z0-9][a-z0-9-]*$/

        if name.isEmpty {
            errors.append(.emptyName)
        } else if name.wholeMatch(of: namePattern) == nil {
            errors.append(.invalidNameFormat)
        } else if existingNames.contains(name) {
            errors.append(.duplicateName(name))
        }

        let maxCPU = max(1, host.cpuCount)
        if cpu < 1 || cpu > maxCPU {
            errors.append(.invalidCPU(min: 1, max: maxCPU))
        }

        let maxMemory = max(1, host.memoryGB - 2)
        if memoryGB < 1 || memoryGB > maxMemory {
            errors.append(.invalidMemory(min: 1, max: maxMemory))
        }

        if diskGB < Self.minimumDiskGB {
            errors.append(.invalidDisk(min: Self.minimumDiskGB))
        }

        if rosetta {
            if !host.isAppleSilicon {
                errors.append(.rosettaRequiresAppleSilicon)
            }
            if vmType != .vz {
                errors.append(.rosettaRequiresVZ)
            }
        }

        return errors
    }

    func buildArguments() -> [String] {
        var args = [
            "start",
            name,
            "--runtime", runtime.rawValue,
            "--vm-type", vmType.rawValue,
            "--arch", arch.rawValue,
            "--cpu", "\(cpu)",
            "--memory", "\(memoryGB)",
            "--disk", "\(diskGB)",
        ]
        if kubernetes {
            args.append("--kubernetes")
        }
        if rosetta {
            args.append("--vz-rosetta")
        }
        if networkAddress {
            args.append("--network-address")
        }
        return args
    }

    func commandPreview(executableName: String = "colima") -> String {
        ([executableName] + buildArguments()).joined(separator: " ")
    }
}
