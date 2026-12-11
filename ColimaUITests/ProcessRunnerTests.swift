import Foundation
import Testing
@testable import ColimaUI

@Suite("ProcessRunner")
struct ProcessRunnerTests {
    private let runner = ProcessRunner()

    @Test("Captures stdout from successful command")
    func runEchoSuccess() async throws {
        let output = try await runner.run(URL(fileURLWithPath: "/bin/echo"), arguments: ["hello-colima"])
        #expect(output.trimmingCharacters(in: .whitespacesAndNewlines) == "hello-colima")
    }

    @Test("Propagates non-zero exit code and stderr")
    func runFailureWithStderr() async {
        let missingPath = "/nonexistent_colima_ui_test_path_\(UUID().uuidString)"
        do {
            _ = try await runner.run(URL(fileURLWithPath: "/bin/ls"), arguments: [missingPath])
            Issue.record("Expected CommandError.failed")
        } catch let error as CommandError {
            guard case .failed(_, let exitCode, let stderr) = error else {
                Issue.record("Unexpected error case: \(error)")
                return
            }
            #expect(exitCode != 0)
            #expect(!stderr.isEmpty)
        } catch {
            Issue.record("Unexpected error type: \(error)")
        }
    }

    @Test("Handles large stdout (>128KB) without pipe deadlock")
    func largeStdoutNoDeadlock() async throws {
        let output = try await runner.run(
            URL(fileURLWithPath: "/usr/bin/seq"),
            arguments: ["1", "25000"],
            timeout: 5
        )
        let lines = output.split(separator: "\n")
        #expect(lines.count == 25000)
        #expect(lines.first == "1")
        #expect(lines.last == "25000")
    }

    @Test("Streams lines from command output")
    func streamMultiLineOutput() async throws {
        var collected: [String] = []
        for try await line in runner.stream(URL(fileURLWithPath: "/usr/bin/seq"), arguments: ["1", "5"]) {
            collected.append(line)
        }
        #expect(collected == ["1", "2", "3", "4", "5"])
    }

    @Test("Terminates subprocess on timeout")
    func runTimesOut() async {
        do {
            _ = try await runner.run(
                URL(fileURLWithPath: "/bin/sleep"),
                arguments: ["10"],
                timeout: 0.2
            )
            Issue.record("Expected CommandError.timedOut")
        } catch let error as CommandError {
            guard case .timedOut = error else {
                Issue.record("Expected .timedOut, got \(error)")
                return
            }
        } catch {
            Issue.record("Unexpected error: \(error)")
        }
    }

    @Test("Terminates subprocess on task cancellation")
    func runCancelsCleanly() async {
        let task = Task {
            try await runner.run(URL(fileURLWithPath: "/bin/sleep"), arguments: ["10"])
        }
        try? await Task.sleep(for: .milliseconds(100))
        task.cancel()

        do {
            _ = try await task.value
            Issue.record("Expected cancellation error")
        } catch let error as CommandError {
            guard case .cancelled = error else {
                Issue.record("Expected .cancelled, got \(error)")
                return
            }
        } catch is CancellationError {
            // Acceptable if cancellation triggered before task body ran.
        } catch {
            Issue.record("Unexpected error: \(error)")
        }
    }
}
