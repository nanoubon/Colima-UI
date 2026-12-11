import Foundation

/// External CLI binaries required or optionally used by Colima UI.
enum BinaryKind: String, CaseIterable, Sendable {
    case colima
    case docker

    var userDefaultsKey: String {
        "binaryOverride.\(rawValue)"
    }
}

/// Snapshot of resolved binary URLs.
struct BinaryResolution: Equatable, Sendable {
    let colima: URL?
    let docker: URL?

    var isColimaAvailable: Bool { colima != nil }
    var isDockerAvailable: Bool { docker != nil }
}

/// Resolves executable paths for external CLIs.
protocol BinaryLocating: Sendable {
    func locate(_ binary: BinaryKind) -> URL?
    func locateAll() -> BinaryResolution
}

/// Locates `colima` and `docker` binaries via user overrides and standard Homebrew/system paths.
struct BinaryLocator: BinaryLocating, Sendable {
    static let defaultSearchDirectories: [String] = [
        "/opt/homebrew/bin",
        "/usr/local/bin",
    ]

    private let overrideProvider: @Sendable (BinaryKind) -> String?
    private let searchDirectories: [String]
    private let isExecutable: @Sendable (String) -> Bool

    init(
        overrideProvider: @escaping @Sendable (BinaryKind) -> String? = { _ in nil },
        searchDirectories: [String] = BinaryLocator.defaultSearchDirectories,
        isExecutable: @escaping @Sendable (String) -> Bool = BinaryLocator.defaultIsExecutable
    ) {
        self.overrideProvider = overrideProvider
        self.searchDirectories = searchDirectories
        self.isExecutable = isExecutable
    }

    static func live(defaults: UserDefaults = .standard) -> BinaryLocator {
        // Capture primitive overrides or read UserDefaults safely using Sendable key lookup.
        nonisolated(unsafe) let userDefaults = defaults
        return BinaryLocator(
            overrideProvider: { kind in
                userDefaults.string(forKey: kind.userDefaultsKey)
            },
            searchDirectories: defaultSearchDirectories,
            isExecutable: defaultIsExecutable
        )
    }

    func locate(_ binary: BinaryKind) -> URL? {
        if let rawOverride = overrideProvider(binary) {
            let trimmed = rawOverride.trimmingCharacters(in: .whitespacesAndNewlines)
            if !trimmed.isEmpty {
                let expanded = (trimmed as NSString).expandingTildeInPath
                if isExecutable(expanded) {
                    return URL(fileURLWithPath: expanded)
                }
            }
        }

        for directory in searchDirectories {
            let candidate = (directory as NSString).appendingPathComponent(binary.rawValue)
            if isExecutable(candidate) {
                return URL(fileURLWithPath: candidate)
            }
        }

        return nil
    }

    func locateAll() -> BinaryResolution {
        BinaryResolution(
            colima: locate(.colima),
            docker: locate(.docker)
        )
    }

    static func defaultIsExecutable(_ path: String) -> Bool {
        var isDirectory: ObjCBool = false
        guard FileManager.default.fileExists(atPath: path, isDirectory: &isDirectory),
              !isDirectory.boolValue else {
            return false
        }
        return FileManager.default.isExecutableFile(atPath: path)
    }
}
