import Foundation
import Testing
@testable import ColimaUI

@Suite("ColimaService")
struct ColimaServiceTests {
    @Test("listProfiles sends exact CLI args and timeout")
    func listProfilesArguments() async throws {
        let runner = MockRunner()
        runner.setRunHandler { _ in
            #"{"name":"default","status":"Running","arch":"aarch64","cpus":2,"memory":2147483648,"disk":107374182400,"runtime":"docker"}"#
        }
        let locator = MockBinaryLocator()
        let service = ColimaService(runner: runner, locator: locator)

        let profiles = try await service.listProfiles()

        #expect(profiles.count == 1)
        #expect(profiles[0].name == "default")
        #expect(runner.invocations.count == 1)
        #expect(runner.invocations[0].executable.path == "/opt/homebrew/bin/colima")
        #expect(runner.invocations[0].arguments == ["list", "--json"])
        #expect(runner.invocations[0].timeout == ContainerEngineSupport.defaultQueryTimeout)
    }

    @Test("status, stop, and delete forward expected arguments")
    func statusStopDeleteArguments() async throws {
        let runner = MockRunner()
        runner.setRunHandler { invocation in
            if invocation.arguments.first == "status" {
                return #"{"display_name":"work","driver":"vz","runtime":"containerd","cpu":4}"#
            }
            return ""
        }
        let service = ColimaService(runner: runner, locator: MockBinaryLocator())

        let status = try await service.status(profile: "work")
        try await service.stop(profile: "work")
        try await service.delete(profile: "work")

        #expect(status.displayName == "work")
        #expect(status.cpu == 4)
        #expect(runner.invocations.map(\.arguments) == [
            ["status", "-p", "work", "--json"],
            ["stop", "work"],
            ["delete", "work", "--force"],
        ])
    }

    @Test("start and restart stream output lines")
    func startAndRestartStream() async throws {
        let runner = MockRunner()
        runner.setStreamHandler { _, args in
            AsyncThrowingStream { continuation in
                continuation.yield("INFO starting \(args.last ?? "")")
                continuation.yield("INFO done")
                continuation.finish()
            }
        }
        let service = ColimaService(runner: runner, locator: MockBinaryLocator())

        var lines: [String] = []
        for try await line in service.start(profile: "dev") {
            lines.append(line)
        }
        for try await line in service.restart(profile: "dev") {
            lines.append(line)
        }

        #expect(lines.count == 4)
        #expect(runner.invocations.map(\.arguments) == [
            ["start", "dev"],
            ["restart", "dev"],
        ])
    }

    @Test("Throws CommandError.binaryNotFound when colima binary is missing")
    func missingColimaBinaryThrows() async {
        let locator = MockBinaryLocator(colimaURL: nil, dockerURL: nil)
        let service = ColimaService(runner: MockRunner(), locator: locator)

        await #expect(throws: CommandError.self) {
            _ = try await service.listProfiles()
        }

        do {
            for try await _ in service.start(profile: "default") {}
            Issue.record("Expected binaryNotFound error from start stream")
        } catch let error as CommandError {
            guard case .binaryNotFound(let name, _) = error else {
                Issue.record("Unexpected CommandError: \(error)")
                return
            }
            #expect(name == "colima")
        } catch {
            Issue.record("Unexpected error: \(error)")
        }
    }

    @Test("Docker context list and switch call docker binary")
    func dockerContextCommands() async throws {
        let runner = MockRunner()
        runner.setRunHandler { invocation in
            if invocation.arguments == ["context", "ls", "--format", "json"] {
                return #"{"Current":true,"Name":"colima","DockerEndpoint":"unix:///tmp/docker.sock"}"#
            }
            return ""
        }
        let service = ColimaService(runner: runner, locator: MockBinaryLocator())

        let contexts = try await service.listDockerContexts()
        try await service.useDockerContext("colima-work")

        #expect(contexts.count == 1)
        #expect(contexts[0].name == "colima")
        #expect(runner.invocations[0].executable.path == "/opt/homebrew/bin/docker")
        #expect(runner.invocations[1].arguments == ["context", "use", "colima-work"])
    }

    @Test("Reads and writes colima.yaml inside profile directory")
    func configFileReadWrite() async throws {
        let tempHome = FileManager.default.temporaryDirectory
            .appendingPathComponent("colima-ui-test-\(UUID().uuidString)", isDirectory: true)
        defer { try? FileManager.default.removeItem(at: tempHome) }

        let service = ColimaService(runner: MockRunner(), locator: MockBinaryLocator(), homeDirectory: tempHome)
        let yaml = "cpu: 4\nmemory: 8\n"

        try await service.writeConfig(yaml, for: "staging")
        let loaded = try await service.readConfig(for: "staging")

        #expect(loaded == yaml)
        #expect(service.configFileURL(for: "staging").path == tempHome.appendingPathComponent(".colima/staging/colima.yaml").path)
    }

    @Test("AppleScript generation safely escapes quotes and backslashes")
    func appleScriptEscaping() {
        let script = ColimaService.shellAppleScript(for: #"foo"bar'baz\qux"#)
        #expect(script.contains(#"tell application "Terminal""#))
        #expect(script.contains(#"'colima' ssh -p 'foo\"bar'\\''baz\\qux'"#))

        // Uses the located binary path (Settings override), shell-quoted.
        let custom = ColimaService.shellAppleScript(for: "dev", colimaPath: "/opt/my tools/colima")
        #expect(custom.contains("'/opt/my tools/colima' ssh -p 'dev'"))
    }
}
