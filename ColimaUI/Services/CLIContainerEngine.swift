import Foundation

/// Executes container and image commands through a container CLI:
/// `docker --context <name>` (docker runtime) or `colima nerdctl -p <profile> --` (containerd runtime).
actor CLIContainerEngine: ContainerEngine {
    nonisolated let capabilities: ContainerEngineCapabilities
    nonisolated let contextLabel: String

    private let binary: BinaryKind
    private let argumentPrefix: [String]
    /// Already shell-escaped arguments placed between the binary and `exec` in the Terminal command.
    private let shellArgumentPrefix: String
    private let runner: any CommandRunner
    private let locator: any BinaryLocating
    private let decoder = JSONDecoder()

    private init(
        binary: BinaryKind,
        argumentPrefix: [String],
        shellArgumentPrefix: String,
        capabilities: ContainerEngineCapabilities,
        contextLabel: String,
        runner: any CommandRunner,
        locator: any BinaryLocating
    ) {
        self.binary = binary
        self.argumentPrefix = argumentPrefix
        self.shellArgumentPrefix = shellArgumentPrefix
        self.capabilities = capabilities
        self.contextLabel = contextLabel
        self.runner = runner
        self.locator = locator
    }

    static func docker(
        contextName: String,
        runner: any CommandRunner = ProcessRunner(),
        locator: any BinaryLocating = BinaryLocator.live()
    ) -> CLIContainerEngine {
        CLIContainerEngine(
            binary: .docker,
            argumentPrefix: ["--context", contextName],
            shellArgumentPrefix: "--context \(ContainerEngineSupport.shellEscape(contextName))",
            capabilities: .docker,
            contextLabel: contextName,
            runner: runner,
            locator: locator
        )
    }

    static func nerdctl(
        profileName: String,
        runner: any CommandRunner = ProcessRunner(),
        locator: any BinaryLocating = BinaryLocator.live()
    ) -> CLIContainerEngine {
        CLIContainerEngine(
            binary: .colima,
            argumentPrefix: ["nerdctl", "-p", profileName, "--"],
            shellArgumentPrefix: "nerdctl -p \(ContainerEngineSupport.shellEscape(profileName)) --",
            capabilities: .nerdctl,
            contextLabel: profileName,
            runner: runner,
            locator: locator
        )
    }

    // MARK: - Containers

    func listContainers() async throws -> [Container] {
        let output = try await runQuery(["ps", "-a", "--format", "{{json .}}"])
        return JSONLinesParser.decodeLines(Container.self, from: output, decoder: decoder)
    }

    func startContainer(_ id: String) async throws {
        _ = try await runMutation(["start", id])
    }

    func stopContainer(_ id: String) async throws {
        _ = try await runMutation(["stop", id])
    }

    func restartContainer(_ id: String) async throws {
        _ = try await runMutation(["restart", id])
    }

    func pauseContainer(_ id: String) async throws {
        _ = try await runMutation(["pause", id])
    }

    func unpauseContainer(_ id: String) async throws {
        _ = try await runMutation(["unpause", id])
    }

    func killContainer(_ id: String) async throws {
        _ = try await runMutation(["kill", id])
    }

    func removeContainer(_ id: String, force: Bool) async throws {
        let args = force ? ["rm", "-f", id] : ["rm", id]
        _ = try await runMutation(args)
    }

    nonisolated func streamLogs(
        containerID: String,
        tail: Int = 500,
        timestamps: Bool = true
    ) -> AsyncThrowingStream<String, Error> {
        var args = ["logs", "-f", "--tail", "\(max(0, tail))"]
        if timestamps {
            args.append("--timestamps")
        }
        args.append(containerID)
        return streamCommand(args)
    }

    func containerStats() async throws -> [ContainerStats] {
        let output = try await runQuery(["stats", "--no-stream", "--format", "{{json .}}"])
        return JSONLinesParser.decodeLines(ContainerStats.self, from: output, decoder: decoder)
    }

    func inspectContainer(_ id: String) async throws -> ContainerInspectInfo {
        let output = try await runQuery(["inspect", id])
        return try ContainerInspectInfo.parse(fromJSON: output)
    }

    @discardableResult
    func pruneContainers() async throws -> String {
        let output = try await runMutation(["container", "prune", "-f"])
        return output.trimmingCharacters(in: .whitespacesAndNewlines)
    }

    nonisolated func execShellAppleScript(containerID: String) -> String {
        let escapedID = ContainerEngineSupport.shellEscape(containerID)
        let exe = ContainerEngineSupport.shellEscape(locator.locate(binary)?.path ?? binary.rawValue)
        let shellCommand = "\(exe) \(shellArgumentPrefix) exec -it \(escapedID) sh -c 'command -v bash >/dev/null 2>&1 && exec bash || exec sh'"
        return ContainerEngineSupport.terminalAppleScript(shellCommand: shellCommand)
    }

    // MARK: - Images

    func listImages() async throws -> [DockerImage] {
        let output = try await runQuery(["images", "--format", "{{json .}}"])
        return JSONLinesParser.decodeLines(DockerImage.self, from: output, decoder: decoder)
    }

    nonisolated func pullImage(_ reference: String) -> AsyncThrowingStream<String, Error> {
        streamCommand(["pull", reference])
    }

    func removeImage(_ id: String, force: Bool) async throws {
        let args = force ? ["rmi", "-f", id] : ["rmi", id]
        _ = try await runMutation(args)
    }

    func tagImage(source: String, target: String) async throws {
        _ = try await runMutation(["tag", source, target])
    }

    func inspectImage(_ id: String) async throws -> ImageInspectInfo {
        let output = try await runQuery(["image", "inspect", id])
        return try ImageInspectInfo.parse(fromJSON: output)
    }

    func imageHistory(_ id: String) async throws -> [ImageHistoryLayer] {
        let output = try await runQuery(["history", id, "--format", "{{json .}}"])
        return JSONLinesParser.decodeLines(ImageHistoryLayer.self, from: output, decoder: decoder)
    }

    @discardableResult
    func pruneImages(allUnused: Bool) async throws -> String {
        let args = allUnused ? ["image", "prune", "-a", "-f"] : ["image", "prune", "-f"]
        let output = try await runMutation(args)
        return output.trimmingCharacters(in: .whitespacesAndNewlines)
    }

    func systemDiskUsage() async throws -> [SystemDiskUsage] {
        // `nerdctl` does not provide Docker-compatible JSON `system df` output.
        guard capabilities.supportsSystemDF else { return [] }
        let output = try await runQuery(["system", "df", "--format", "{{json .}}"])
        return JSONLinesParser.decodeLines(SystemDiskUsage.self, from: output, decoder: decoder)
    }

    func listVolumes() async throws -> [DockerVolume] {
        let output = try await runQuery(["volume", "ls", "--format", "{{json .}}"])
        var volumes = JSONLinesParser.decodeLines(DockerVolume.self, from: output, decoder: decoder)
        guard capabilities.supportsVolumeInUse else { return volumes }

        // "Dangling" means no container (running or stopped) references the volume.
        let usedOutput = try await runQuery(["volume", "ls", "-q", "--filter", "dangling=false"])
        let usedNames = Set(usedOutput.split(whereSeparator: \.isNewline).map(String.init))
        for index in volumes.indices {
            volumes[index].inUse = usedNames.contains(volumes[index].name)
        }
        return volumes
    }

    func removeVolume(_ name: String) async throws {
        _ = try await runMutation(["volume", "rm", name])
    }

    @discardableResult
    func pruneVolumes() async throws -> String {
        // `-a`: since Docker 23 a plain prune only removes anonymous volumes.
        let output = try await runMutation(["volume", "prune", "-a", "-f"])
        return output.trimmingCharacters(in: .whitespacesAndNewlines)
    }

    @discardableResult
    func runContainer(_ config: RunContainerConfig) async throws -> String {
        let output = try await runMutation(config.buildRunArguments())
        return output.trimmingCharacters(in: .whitespacesAndNewlines)
    }

    // MARK: - Helpers

    private nonisolated func prefixedArguments(_ arguments: [String]) -> [String] {
        argumentPrefix + arguments
    }

    private func runQuery(_ arguments: [String]) async throws -> String {
        let exe = try ContainerEngineSupport.requireBinary(binary, locator: locator)
        return try await runner.run(
            exe,
            arguments: prefixedArguments(arguments),
            timeout: ContainerEngineSupport.defaultQueryTimeout
        )
    }

    private func runMutation(_ arguments: [String]) async throws -> String {
        let exe = try ContainerEngineSupport.requireBinary(binary, locator: locator)
        return try await runner.run(
            exe,
            arguments: prefixedArguments(arguments),
            timeout: nil
        )
    }

    private nonisolated func streamCommand(_ arguments: [String]) -> AsyncThrowingStream<String, Error> {
        guard let exe = locator.locate(binary) else {
            return ContainerEngineSupport.failedStream(for: binary)
        }
        return runner.stream(exe, arguments: prefixedArguments(arguments))
    }
}
