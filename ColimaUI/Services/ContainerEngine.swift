import Foundation

/// Feature capabilities supported by a container runtime backend.
struct ContainerEngineCapabilities: Equatable, Sendable {
    let supportsSystemDF: Bool
    /// `volume ls --filter dangling=false`; not verified for nerdctl, so volumes there show no in-use state.
    let supportsVolumeInUse: Bool

    static let docker = ContainerEngineCapabilities(supportsSystemDF: true, supportsVolumeInUse: true)
    static let nerdctl = ContainerEngineCapabilities(supportsSystemDF: false, supportsVolumeInUse: false)
}

/// Runtime backend abstraction for container and image operations.
protocol ContainerEngine: Sendable {
    var capabilities: ContainerEngineCapabilities { get }
    var contextLabel: String { get }

    func listContainers() async throws -> [Container]
    func startContainer(_ id: String) async throws
    func stopContainer(_ id: String) async throws
    func restartContainer(_ id: String) async throws
    func pauseContainer(_ id: String) async throws
    func unpauseContainer(_ id: String) async throws
    func killContainer(_ id: String) async throws
    func removeContainer(_ id: String, force: Bool) async throws
    func streamLogs(containerID: String, tail: Int, timestamps: Bool) -> AsyncThrowingStream<String, Error>
    func containerStats() async throws -> [ContainerStats]
    func inspectContainer(_ id: String) async throws -> ContainerInspectInfo
    @discardableResult
    func pruneContainers() async throws -> String
    func execShellAppleScript(containerID: String) -> String

    func listImages() async throws -> [DockerImage]
    func pullImage(_ reference: String) -> AsyncThrowingStream<String, Error>
    func removeImage(_ id: String, force: Bool) async throws
    func tagImage(source: String, target: String) async throws
    func inspectImage(_ id: String) async throws -> ImageInspectInfo
    func imageHistory(_ id: String) async throws -> [ImageHistoryLayer]
    @discardableResult
    func pruneImages(allUnused: Bool) async throws -> String
    func systemDiskUsage() async throws -> [SystemDiskUsage]

    func listVolumes() async throws -> [DockerVolume]
    func removeVolume(_ name: String) async throws
    @discardableResult
    func pruneVolumes() async throws -> String
    @discardableResult
    func runContainer(_ config: RunContainerConfig) async throws -> String
}

extension ContainerEngine {
    func streamLogs(containerID: String, tail: Int = 500) -> AsyncThrowingStream<String, Error> {
        streamLogs(containerID: containerID, tail: tail, timestamps: true)
    }
}

/// Shared CLI helper functions used by `CLIContainerEngine` and `ColimaService`.
enum ContainerEngineSupport {
    static let defaultQueryTimeout: TimeInterval = 15

    static func requireBinary(_ kind: BinaryKind, locator: any BinaryLocating) throws -> URL {
        if let url = locator.locate(kind) {
            return url
        }
        throw CommandError.binaryNotFound(
            name: kind.rawValue,
            searchedPaths: BinaryLocator.defaultSearchDirectories.map {
                ($0 as NSString).appendingPathComponent(kind.rawValue)
            }
        )
    }

    static func failedStream(for kind: BinaryKind) -> AsyncThrowingStream<String, Error> {
        AsyncThrowingStream { continuation in
            continuation.finish(
                throwing: CommandError.binaryNotFound(
                    name: kind.rawValue,
                    searchedPaths: BinaryLocator.defaultSearchDirectories.map {
                        ($0 as NSString).appendingPathComponent(kind.rawValue)
                    }
                )
            )
        }
    }

    static func shellEscape(_ value: String) -> String {
        "'" + value.replacingOccurrences(of: "'", with: "'\\''") + "'"
    }

    static func terminalAppleScript(shellCommand: String) -> String {
        let escaped = shellCommand
            .replacingOccurrences(of: "\\", with: "\\\\")
            .replacingOccurrences(of: "\"", with: "\\\"")
        return """
        tell application "Terminal"
            activate
            do script "\(escaped)"
        end tell
        """
    }
}
