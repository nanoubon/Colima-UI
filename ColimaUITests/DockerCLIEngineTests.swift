import Foundation
import Testing
@testable import ColimaUI

private final class BundleToken {}

@Suite("DockerCLIEngine")
struct DockerCLIEngineTests {
    private func loadFixture(_ name: String) throws -> String {
        let bundle = Bundle(for: BundleToken.self)
        let components = name.split(separator: ".", maxSplits: 1).map(String.init)
        let url = try #require(
            bundle.url(forResource: components[0], withExtension: components.count > 1 ? components[1] : nil)
        )
        return try String(contentsOf: url, encoding: .utf8)
    }

    @Test("Capabilities and contextLabel reflect Docker context")
    func capabilitiesAndLabel() {
        let engine = CLIContainerEngine.docker(
            contextName: "colima-work",
            runner: MockRunner(),
            locator: MockBinaryLocator()
        )
        #expect(engine.capabilities == .docker)
        #expect(engine.contextLabel == "colima-work")
    }

    @Test("Volume commands parse JSON lines and prefix --context")
    func volumeCommands() async throws {
        let runner = MockRunner()
        runner.setRunHandler { invocation in
            guard invocation.arguments.contains("ls") else { return "" }
            if invocation.arguments.contains("dangling=false") { return "pgdata\n" }
            return """
            {"Availability":"N/A","Driver":"local","Labels":"","Mountpoint":"/var/lib/docker/volumes/pgdata/_data","Name":"pgdata","Scope":"local","Size":"N/A"}
            {"Driver":"local","Name":"cache"}
            """
        }
        let engine = CLIContainerEngine.docker(contextName: "colima-dev", runner: runner, locator: MockBinaryLocator())

        let volumes = try await engine.listVolumes()
        try await engine.removeVolume("pgdata")
        try await engine.pruneVolumes()

        #expect(volumes == [
            DockerVolume(name: "pgdata", driver: "local", inUse: true),
            DockerVolume(name: "cache", driver: "local", inUse: false),
        ])
        #expect(runner.invocations.map(\.arguments) == [
            ["--context", "colima-dev", "volume", "ls", "--format", "{{json .}}"],
            ["--context", "colima-dev", "volume", "ls", "-q", "--filter", "dangling=false"],
            ["--context", "colima-dev", "volume", "rm", "pgdata"],
            ["--context", "colima-dev", "volume", "prune", "-a", "-f"],
        ])
    }

    @Test("All container query and lifecycle commands prefix --context")
    func containerCommandsPrefixContext() async throws {
        let psRaw = try loadFixture("docker-ps.jsonl")
        let statsRaw = try loadFixture("docker-stats.jsonl")
        let inspectRaw = try loadFixture("docker-inspect.json")

        let runner = MockRunner()
        runner.setRunHandler { invocation in
            if invocation.arguments.contains("ps") { return psRaw }
            if invocation.arguments.contains("stats") { return statsRaw }
            if invocation.arguments.contains("inspect") { return inspectRaw }
            if invocation.arguments.contains("prune") { return "Total reclaimed space: 12.4MB\n" }
            return ""
        }

        let engine = CLIContainerEngine.docker(
            contextName: "colima-dev",
            runner: runner,
            locator: MockBinaryLocator()
        )

        let containers = try await engine.listContainers()
        try await engine.startContainer("c1")
        try await engine.stopContainer("c1")
        try await engine.restartContainer("c1")
        try await engine.pauseContainer("c1")
        try await engine.unpauseContainer("c1")
        try await engine.killContainer("c1")
        try await engine.removeContainer("c1", force: false)
        try await engine.removeContainer("c1", force: true)
        let stats = try await engine.containerStats()
        let inspect = try await engine.inspectContainer("c1")
        let pruned = try await engine.pruneContainers()

        #expect(containers.count == 4)
        #expect(stats.count == 2)
        #expect(inspect.name == "web")
        #expect(pruned == "Total reclaimed space: 12.4MB")

        #expect(runner.invocations.allSatisfy { $0.executable.path == "/opt/homebrew/bin/docker" })
        #expect(runner.invocations.map(\.arguments) == [
            ["--context", "colima-dev", "ps", "-a", "--format", "{{json .}}"],
            ["--context", "colima-dev", "start", "c1"],
            ["--context", "colima-dev", "stop", "c1"],
            ["--context", "colima-dev", "restart", "c1"],
            ["--context", "colima-dev", "pause", "c1"],
            ["--context", "colima-dev", "unpause", "c1"],
            ["--context", "colima-dev", "kill", "c1"],
            ["--context", "colima-dev", "rm", "c1"],
            ["--context", "colima-dev", "rm", "-f", "c1"],
            ["--context", "colima-dev", "stats", "--no-stream", "--format", "{{json .}}"],
            ["--context", "colima-dev", "inspect", "c1"],
            ["--context", "colima-dev", "container", "prune", "-f"],
        ])

        #expect(runner.invocations[0].timeout == ContainerEngineSupport.defaultQueryTimeout)
        #expect(runner.invocations[1].timeout == nil)
        #expect(runner.invocations[9].timeout == ContainerEngineSupport.defaultQueryTimeout)
        #expect(runner.invocations[10].timeout == ContainerEngineSupport.defaultQueryTimeout)
    }

    @Test("Image commands, runContainer, and streams forward expected arguments")
    func imageCommandsAndStreams() async throws {
        let imagesRaw = try loadFixture("docker-images.jsonl")
        let historyRaw = try loadFixture("docker-history.jsonl")
        let dfRaw = try loadFixture("docker-system-df.jsonl")
        let imageInspectJSON = #"[{"Id":"sha256:abc","Architecture":"arm64","Os":"linux","Created":"2026-12-01","Config":{"Env":["A=1"]}}]"#

        let runner = MockRunner()
        runner.setRunHandler { invocation in
            if invocation.arguments.contains("images") { return imagesRaw }
            if invocation.arguments.contains("history") { return historyRaw }
            if invocation.arguments.contains("df") { return dfRaw }
            if invocation.arguments.contains("inspect") { return imageInspectJSON }
            if invocation.arguments.contains("prune") { return "Total reclaimed space: 14.2MB\n" }
            if invocation.arguments.contains("run") { return "new_container_id\n" }
            return ""
        }
        runner.setStreamHandler { _, args in
            AsyncThrowingStream { continuation in
                continuation.yield("stream: \(args.joined(separator: " "))")
                continuation.finish()
            }
        }

        let engine = CLIContainerEngine.docker(
            contextName: "colima",
            runner: runner,
            locator: MockBinaryLocator()
        )

        let images = try await engine.listImages()
        let inspect = try await engine.inspectImage("nginx:1.25-alpine")
        let history = try await engine.imageHistory("nginx:1.25-alpine")
        let df = try await engine.systemDiskUsage()
        try await engine.tagImage(source: "nginx:1.25-alpine", target: "mynginx:dev")
        try await engine.removeImage("img1", force: false)
        try await engine.removeImage("img1", force: true)
        let pruneDangling = try await engine.pruneImages(allUnused: false)
        let pruneAll = try await engine.pruneImages(allUnused: true)
        let containerID = try await engine.runContainer(RunContainerConfig(image: "nginx:1.25-alpine", name: "web-test"))

        var logLines: [String] = []
        for try await line in engine.streamLogs(containerID: "c1", tail: 250, timestamps: true) {
            logLines.append(line)
        }
        var pullLines: [String] = []
        for try await line in engine.pullImage("nginx:latest") {
            pullLines.append(line)
        }

        #expect(images.count == 3)
        #expect(inspect.architecture == "arm64")
        #expect(history.count == 3)
        #expect(df.count == 4)
        #expect(pruneDangling == "Total reclaimed space: 14.2MB")
        #expect(pruneAll == "Total reclaimed space: 14.2MB")
        #expect(containerID == "new_container_id")
        #expect(logLines == ["stream: --context colima logs -f --tail 250 --timestamps c1"])
        #expect(pullLines == ["stream: --context colima pull nginx:latest"])

        #expect(runner.invocations.map(\.arguments) == [
            ["--context", "colima", "images", "--format", "{{json .}}"],
            ["--context", "colima", "image", "inspect", "nginx:1.25-alpine"],
            ["--context", "colima", "history", "nginx:1.25-alpine", "--format", "{{json .}}"],
            ["--context", "colima", "system", "df", "--format", "{{json .}}"],
            ["--context", "colima", "tag", "nginx:1.25-alpine", "mynginx:dev"],
            ["--context", "colima", "rmi", "img1"],
            ["--context", "colima", "rmi", "-f", "img1"],
            ["--context", "colima", "image", "prune", "-f"],
            ["--context", "colima", "image", "prune", "-a", "-f"],
            ["--context", "colima", "run", "-d", "--name", "web-test", "nginx:1.25-alpine"],
            ["--context", "colima", "logs", "-f", "--tail", "250", "--timestamps", "c1"],
            ["--context", "colima", "pull", "nginx:latest"],
        ])
    }

    @Test("execShellAppleScript safely escapes contextName and containerID with sh fallback")
    func execShellAppleScriptEscaping() {
        let engine = CLIContainerEngine.docker(
            contextName: #"colima-"dev"#,
            runner: MockRunner(),
            locator: MockBinaryLocator()
        )
        let script = engine.execShellAppleScript(containerID: #"web'1\test"#)

        #expect(script.contains(#"tell application "Terminal""#))
        #expect(script.contains("'/opt/homebrew/bin/docker' --context"))
        #expect(script.contains("exec -it"))
        #expect(script.contains("bash"))
        #expect(script.contains("exec sh"))
        #expect(script.contains(#"colima-\"dev"#))
        #expect(script.contains(#"web'\\''1\\test"#))
    }

    @Test("Throws CommandError.binaryNotFound when docker is missing")
    func missingDockerBinary() async {
        let locator = MockBinaryLocator(colimaURL: URL(fileURLWithPath: "/opt/homebrew/bin/colima"), dockerURL: nil)
        let engine = CLIContainerEngine.docker(contextName: "colima", runner: MockRunner(), locator: locator)

        await #expect(throws: CommandError.self) {
            _ = try await engine.listContainers()
        }

        do {
            for try await _ in engine.pullImage("nginx:latest") {}
            Issue.record("Expected binaryNotFound from pullImage")
        } catch let error as CommandError {
            guard case .binaryNotFound(let name, _) = error else {
                Issue.record("Unexpected error: \(error)")
                return
            }
            #expect(name == "docker")
        } catch {
            Issue.record("Unexpected error: \(error)")
        }
    }
}
