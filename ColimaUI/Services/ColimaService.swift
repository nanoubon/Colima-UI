import Foundation

/// Protocol for Colima and Docker context operations consumed by `ProfileStore`.
protocol ColimaServicing: Sendable {
    func listProfiles() async throws -> [ColimaProfile]
    func status(profile: String) async throws -> ColimaStatus
    func start(profile: String) -> AsyncThrowingStream<String, Error>
    func createAndStart(config: ProfileCreateConfig) -> AsyncThrowingStream<String, Error>
    func stop(profile: String) async throws
    func restart(profile: String) -> AsyncThrowingStream<String, Error>
    func delete(profile: String) async throws
    func listDockerContexts() async throws -> [DockerContext]
    func useDockerContext(_ name: String) async throws
    func configFileURL(for profile: String) -> URL
    func readConfig(for profile: String) async throws -> String
    func writeConfig(_ contents: String, for profile: String) async throws
}

/// Executes `colima` and `docker context` CLI commands through `CommandRunner`.
actor ColimaService: ColimaServicing {
    private let runner: any CommandRunner
    private let locator: any BinaryLocating
    private let homeDirectory: URL
    private let decoder = JSONDecoder()

    init(
        runner: any CommandRunner = ProcessRunner(),
        locator: any BinaryLocating = BinaryLocator.live(),
        homeDirectory: URL = FileManager.default.homeDirectoryForCurrentUser
    ) {
        self.runner = runner
        self.locator = locator
        self.homeDirectory = homeDirectory
    }

    // MARK: - Profiles

    func listProfiles() async throws -> [ColimaProfile] {
        let exe = try ContainerEngineSupport.requireBinary(.colima, locator: locator)
        let output = try await runner.run(
            exe,
            arguments: ["list", "--json"],
            timeout: ContainerEngineSupport.defaultQueryTimeout
        )
        return JSONLinesParser.decodeLines(ColimaProfile.self, from: output, decoder: decoder)
    }

    func status(profile: String) async throws -> ColimaStatus {
        let exe = try ContainerEngineSupport.requireBinary(.colima, locator: locator)
        let output = try await runner.run(
            exe,
            arguments: ["status", "-p", profile, "--json"],
            timeout: ContainerEngineSupport.defaultQueryTimeout
        )
        let trimmed = output.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else {
            throw CommandError.invalidOutput(detail: "Empty status response for profile '\(profile)'.")
        }
        return try decoder.decode(ColimaStatus.self, from: Data(trimmed.utf8))
    }

    nonisolated func start(profile: String) -> AsyncThrowingStream<String, Error> {
        streamColima(arguments: ["start", profile])
    }

    nonisolated func createAndStart(config: ProfileCreateConfig) -> AsyncThrowingStream<String, Error> {
        streamColima(arguments: config.buildArguments())
    }

    func stop(profile: String) async throws {
        let exe = try ContainerEngineSupport.requireBinary(.colima, locator: locator)
        _ = try await runner.run(exe, arguments: ["stop", profile], timeout: nil)
    }

    nonisolated func restart(profile: String) -> AsyncThrowingStream<String, Error> {
        streamColima(arguments: ["restart", profile])
    }

    func delete(profile: String) async throws {
        let exe = try ContainerEngineSupport.requireBinary(.colima, locator: locator)
        _ = try await runner.run(exe, arguments: ["delete", profile, "--force"], timeout: nil)
    }

    // MARK: - Docker Contexts

    func listDockerContexts() async throws -> [DockerContext] {
        let exe = try ContainerEngineSupport.requireBinary(.docker, locator: locator)
        let output = try await runner.run(
            exe,
            arguments: ["context", "ls", "--format", "json"],
            timeout: ContainerEngineSupport.defaultQueryTimeout
        )
        return JSONLinesParser.decodeLines(DockerContext.self, from: output, decoder: decoder)
    }

    func useDockerContext(_ name: String) async throws {
        let exe = try ContainerEngineSupport.requireBinary(.docker, locator: locator)
        _ = try await runner.run(
            exe,
            arguments: ["context", "use", name],
            timeout: ContainerEngineSupport.defaultQueryTimeout
        )
    }

    // MARK: - Config YAML

    nonisolated func configFileURL(for profile: String) -> URL {
        homeDirectory
            .appendingPathComponent(".colima", isDirectory: true)
            .appendingPathComponent(profile, isDirectory: true)
            .appendingPathComponent("colima.yaml", isDirectory: false)
    }

    func readConfig(for profile: String) throws -> String {
        let url = configFileURL(for: profile)
        return try String(contentsOf: url, encoding: .utf8)
    }

    func writeConfig(_ contents: String, for profile: String) throws {
        let url = configFileURL(for: profile)
        let directory = url.deletingLastPathComponent()
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        try contents.write(to: url, atomically: true, encoding: .utf8)
    }

    // MARK: - Helpers

    nonisolated static func dockerContextName(for profile: String) -> String {
        profile == "default" ? "colima" : "colima-\(profile)"
    }

    /// Generates an AppleScript that opens Terminal.app and runs `colima ssh -p <profile>`.
    /// Escapes both POSIX shell single-quote boundaries and AppleScript string literals.
    /// `colimaPath` is the located binary (honors Settings overrides); bare `colima` relies on PATH.
    nonisolated static func shellAppleScript(for profile: String, colimaPath: String = "colima") -> String {
        let shellCommand = "\(ContainerEngineSupport.shellEscape(colimaPath)) ssh -p \(ContainerEngineSupport.shellEscape(profile))"
        return ContainerEngineSupport.terminalAppleScript(shellCommand: shellCommand)
    }

    private nonisolated func streamColima(arguments: [String]) -> AsyncThrowingStream<String, Error> {
        guard let exe = locator.locate(.colima) else {
            return ContainerEngineSupport.failedStream(for: .colima)
        }
        return runner.stream(exe, arguments: arguments)
    }
}
