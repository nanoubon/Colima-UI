import Foundation
import Testing
@testable import ColimaUI

private final class BundleToken {}

@Suite("NerdctlEngine")
struct NerdctlEngineTests {
    private func loadFixture(_ name: String) throws -> String {
        let bundle = Bundle(for: BundleToken.self)
        let components = name.split(separator: ".", maxSplits: 1).map(String.init)
        let url = try #require(
            bundle.url(forResource: components[0], withExtension: components.count > 1 ? components[1] : nil)
        )
        return try String(contentsOf: url, encoding: .utf8)
    }

    @Test("Capabilities disable system df and contextLabel reflects profileName")
    func capabilitiesAndLabel() async throws {
        let runner = MockRunner()
        let engine = CLIContainerEngine.nerdctl(
            profileName: "containerd-dev",
            runner: runner,
            locator: MockBinaryLocator()
        )

        #expect(engine.capabilities == .nerdctl)
        #expect(engine.capabilities.supportsSystemDF == false)
        #expect(engine.contextLabel == "containerd-dev")

        let df = try await engine.systemDiskUsage()
        #expect(df.isEmpty)
        #expect(runner.invocations.isEmpty)
    }

    @Test("Volume list skips the in-use query on nerdctl")
    func volumesWithoutInUse() async throws {
        let runner = MockRunner()
        runner.setRunHandler { _ in #"{"Driver":"local","Name":"pgdata"}"# + "\n" }
        let engine = CLIContainerEngine.nerdctl(profileName: "work", runner: runner, locator: MockBinaryLocator())

        let volumes = try await engine.listVolumes()

        #expect(volumes == [DockerVolume(name: "pgdata", driver: "local", inUse: false)])
        #expect(runner.invocations.count == 1)
    }

    @Test("Runs container and image commands through colima nerdctl -p <profile> --")
    func nerdctlArguments() async throws {
        let psRaw = try loadFixture("docker-ps.jsonl")
        let imagesRaw = try loadFixture("docker-images.jsonl")

        let runner = MockRunner()
        runner.setRunHandler { invocation in
            if invocation.arguments.contains("ps") { return psRaw }
            if invocation.arguments.contains("images") { return imagesRaw }
            if invocation.arguments.contains("run") { return "nerdctl_cid\n" }
            return ""
        }
        runner.setStreamHandler { _, args in
            AsyncThrowingStream { continuation in
                continuation.yield(args.joined(separator: " "))
                continuation.finish()
            }
        }

        let engine = CLIContainerEngine.nerdctl(
            profileName: "work",
            runner: runner,
            locator: MockBinaryLocator()
        )

        let containers = try await engine.listContainers()
        try await engine.startContainer("c1")
        try await engine.stopContainer("c1")
        let images = try await engine.listImages()
        let runID = try await engine.runContainer(RunContainerConfig(image: "alpine:latest"))

        var logs: [String] = []
        for try await line in engine.streamLogs(containerID: "c1", tail: 100, timestamps: false) {
            logs.append(line)
        }
        var pullOutput: [String] = []
        for try await line in engine.pullImage("alpine:latest") {
            pullOutput.append(line)
        }

        #expect(containers.count == 4)
        #expect(images.count == 3)
        #expect(runID == "nerdctl_cid")
        #expect(logs == ["nerdctl -p work -- logs -f --tail 100 c1"])
        #expect(pullOutput == ["nerdctl -p work -- pull alpine:latest"])

        #expect(runner.invocations.allSatisfy { $0.executable.path == "/opt/homebrew/bin/colima" })
        #expect(runner.invocations.map(\.arguments) == [
            ["nerdctl", "-p", "work", "--", "ps", "-a", "--format", "{{json .}}"],
            ["nerdctl", "-p", "work", "--", "start", "c1"],
            ["nerdctl", "-p", "work", "--", "stop", "c1"],
            ["nerdctl", "-p", "work", "--", "images", "--format", "{{json .}}"],
            ["nerdctl", "-p", "work", "--", "run", "-d", "alpine:latest"],
            ["nerdctl", "-p", "work", "--", "logs", "-f", "--tail", "100", "c1"],
            ["nerdctl", "-p", "work", "--", "pull", "alpine:latest"],
        ])
    }

    @Test("execShellAppleScript escapes profileName and containerID with colima nerdctl")
    func execShellAppleScript() {
        let engine = CLIContainerEngine.nerdctl(
            profileName: #"dev'profile"#,
            runner: MockRunner(),
            locator: MockBinaryLocator()
        )
        let script = engine.execShellAppleScript(containerID: #"ctr"1"#)

        #expect(script.contains(#"tell application "Terminal""#))
        #expect(script.contains("'/opt/homebrew/bin/colima' nerdctl -p"))
        #expect(script.contains("exec -it"))
        #expect(script.contains("bash"))
        #expect(script.contains("exec sh"))
        #expect(script.contains(#"dev'\\''profile"#))
        #expect(script.contains(#"ctr\"1"#))
    }

    @Test("Throws CommandError.binaryNotFound when colima binary is missing")
    func missingColimaBinary() async {
        let locator = MockBinaryLocator(colimaURL: nil, dockerURL: URL(fileURLWithPath: "/opt/homebrew/bin/docker"))
        let engine = CLIContainerEngine.nerdctl(profileName: "work", runner: MockRunner(), locator: locator)

        await #expect(throws: CommandError.self) {
            _ = try await engine.listContainers()
        }
    }
}
