import Foundation
import os

/// Abstraction over external process execution so services can be tested with `MockRunner`.
protocol CommandRunner: Sendable {
    func run(_ executable: URL, arguments: [String], timeout: TimeInterval?) async throws -> String
    func stream(_ executable: URL, arguments: [String]) -> AsyncThrowingStream<String, Error>
}

extension CommandRunner {
    func run(_ executable: URL, arguments: [String]) async throws -> String {
        try await run(executable, arguments: arguments, timeout: nil)
    }
}

/// Runs subprocesses using `Foundation.Process` and `Pipe` without blocking the main thread.
final class ProcessRunner: CommandRunner, Sendable {
    private let environment: [String: String]

    init(environment: [String: String] = ProcessRunner.defaultEnvironment()) {
        self.environment = environment
    }

    static func defaultEnvironment() -> [String: String] {
        let current = ProcessInfo.processInfo.environment
        var env: [String: String] = [
            "PATH": "/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin",
            "HOME": FileManager.default.homeDirectoryForCurrentUser.path,
            "LANG": current["LANG"] ?? "en_US.UTF-8",
        ]
        if let user = current["USER"] {
            env["USER"] = user
        }
        if let tmpdir = current["TMPDIR"] {
            env["TMPDIR"] = tmpdir
        }
        return env
    }

    func run(_ executable: URL, arguments: [String], timeout: TimeInterval?) async throws -> String {
        let commandDescription = Self.formatCommand(executable, arguments: arguments)
        let process = Process()
        process.executableURL = executable
        process.arguments = arguments
        process.environment = environment

        let stdoutPipe = Pipe()
        let stderrPipe = Pipe()
        process.standardOutput = stdoutPipe
        process.standardError = stderrPipe

        let state = RunState()

        return try await withTaskCancellationHandler {
            try await withCheckedThrowingContinuation { continuation in
                // onCancel may already have run before the continuation existed; don't launch then.
                guard state.setContinuation(continuation) else {
                    continuation.resume(throwing: CancellationError())
                    return
                }

                // Finish only after both pipes hit EOF and the process exited, so no chunk
                // read concurrently with termination is lost (truncated JSON).
                stdoutPipe.fileHandleForReading.readabilityHandler = { handle in
                    let chunk = handle.availableData
                    if chunk.isEmpty {
                        handle.readabilityHandler = nil
                        state.markStdoutEOF(commandDescription: commandDescription)
                    } else {
                        state.appendStdout(chunk)
                    }
                }

                stderrPipe.fileHandleForReading.readabilityHandler = { handle in
                    let chunk = handle.availableData
                    if chunk.isEmpty {
                        handle.readabilityHandler = nil
                        state.markStderrEOF(commandDescription: commandDescription)
                    } else {
                        state.appendStderr(chunk)
                    }
                }

                process.terminationHandler = { proc in
                    state.markTerminated(exitCode: proc.terminationStatus, commandDescription: commandDescription)
                    // shortcut: waits at most 2s after exit for both pipes to close (a daemonized child can keep
                    // them open); output still buffered then is dropped. Upgrade to a non-blocking drain if the warning shows up.
                    DispatchQueue.global().asyncAfter(deadline: .now() + 2) {
                        if state.isAwaitingEOF {
                            AppLogger.process.warning("Pipes still open 2s after exit, forcing EOF: \(commandDescription, privacy: .public)")
                        }
                        stdoutPipe.fileHandleForReading.readabilityHandler = nil
                        stderrPipe.fileHandleForReading.readabilityHandler = nil
                        state.markStdoutEOF(commandDescription: commandDescription)
                        state.markStderrEOF(commandDescription: commandDescription)
                    }
                }

                do {
                    try process.run()
                } catch {
                    stdoutPipe.fileHandleForReading.readabilityHandler = nil
                    stderrPipe.fileHandleForReading.readabilityHandler = nil
                    state.finishWithError(
                        CommandError.launchFailed(
                            command: commandDescription,
                            underlying: error.localizedDescription
                        )
                    )
                    return
                }
                // Cancelled between setContinuation and launch: onCancel found nothing to terminate.
                if state.isCancelled, process.isRunning {
                    process.terminate()
                }

                if let timeout, timeout > 0 {
                    let timeoutTask = Task.detached {
                        try? await Task.sleep(for: .seconds(timeout))
                        guard !Task.isCancelled else { return }
                        if state.markTimedOut() {
                            AppLogger.process.warning("Timing out command: \(commandDescription, privacy: .public)")
                            if process.isRunning {
                                process.terminate()
                            }
                            state.finishWithError(
                                CommandError.timedOut(command: commandDescription, seconds: timeout)
                            )
                        }
                    }
                    state.setTimeoutTask(timeoutTask)
                }
            }
        } onCancel: {
            if state.markCancelled() {
                if process.isRunning {
                    process.terminate()
                }
                // Throw the standard error so stores' `catch is CancellationError` stays silent.
                state.finishWithError(CancellationError())
            }
        }
    }

    func stream(_ executable: URL, arguments: [String]) -> AsyncThrowingStream<String, Error> {
        let commandDescription = Self.formatCommand(executable, arguments: arguments)
        let env = environment

        return AsyncThrowingStream { continuation in
            let process = Process()
            process.executableURL = executable
            process.arguments = arguments
            process.environment = env

            let stdoutPipe = Pipe()
            let stderrPipe = Pipe()
            process.standardOutput = stdoutPipe
            process.standardError = stderrPipe

            let state = StreamState()

            continuation.onTermination = { _ in
                state.markCancelled()
                stdoutPipe.fileHandleForReading.readabilityHandler = nil
                stderrPipe.fileHandleForReading.readabilityHandler = nil
                if process.isRunning {
                    process.terminate()
                }
            }

            stdoutPipe.fileHandleForReading.readabilityHandler = { handle in
                let chunk = handle.availableData
                if chunk.isEmpty {
                    handle.readabilityHandler = nil
                } else {
                    let lines = state.appendStdoutChunk(chunk)
                    for line in lines {
                        continuation.yield(line)
                    }
                }
            }

            stderrPipe.fileHandleForReading.readabilityHandler = { handle in
                let chunk = handle.availableData
                if chunk.isEmpty {
                    handle.readabilityHandler = nil
                } else {
                    let lines = state.appendStderrChunk(chunk)
                    for line in lines {
                        continuation.yield(line)
                    }
                }
            }

            process.terminationHandler = { proc in
                stdoutPipe.fileHandleForReading.readabilityHandler = nil
                stderrPipe.fileHandleForReading.readabilityHandler = nil

                let remainingOut = stdoutPipe.fileHandleForReading.availableData
                let remainingErr = stderrPipe.fileHandleForReading.availableData
                let trailingLines = state.drainRemaining(stdout: remainingOut, stderr: remainingErr)
                for line in trailingLines {
                    continuation.yield(line)
                }

                if state.isCancelled {
                    continuation.finish(throwing: CommandError.cancelled(command: commandDescription))
                } else if proc.terminationStatus == 0 {
                    continuation.finish()
                } else {
                    let errText = state.collectedStderr
                    continuation.finish(
                        throwing: CommandError.failed(
                            command: commandDescription,
                            exitCode: proc.terminationStatus,
                            stderr: errText
                        )
                    )
                }
            }

            do {
                try process.run()
            } catch {
                stdoutPipe.fileHandleForReading.readabilityHandler = nil
                stderrPipe.fileHandleForReading.readabilityHandler = nil
                continuation.finish(
                    throwing: CommandError.launchFailed(
                        command: commandDescription,
                        underlying: error.localizedDescription
                    )
                )
            }
        }
    }

    private static func formatCommand(_ executable: URL, arguments: [String]) -> String {
        ([executable.lastPathComponent] + arguments).joined(separator: " ")
    }
}

// MARK: - Lock-protected synchronization state

private final class RunState: Sendable {
    private struct Storage: Sendable {
        var continuation: CheckedContinuation<String, Error>?
        var timeoutTask: Task<Void, Never>?
        var stdoutData = Data()
        var stderrData = Data()
        var didResume = false
        var didCancel = false
        var didTimeout = false
        var stdoutEOF = false
        var stderrEOF = false
        var exitCode: Int32?
    }

    private let lock = OSAllocatedUnfairLock(initialState: Storage())

    var isCancelled: Bool {
        lock.withLock { $0.didCancel }
    }

    /// Returns false if cancellation already happened, in which case the caller must not launch.
    func setContinuation(_ continuation: CheckedContinuation<String, Error>) -> Bool {
        lock.withLock { storage in
            guard !storage.didCancel else { return false }
            storage.continuation = continuation
            return true
        }
    }

    var isAwaitingEOF: Bool {
        lock.withLock { !$0.didResume && (!$0.stdoutEOF || !$0.stderrEOF) }
    }

    func markStdoutEOF(commandDescription: String) {
        lock.withLock { $0.stdoutEOF = true }
        finishIfComplete(commandDescription: commandDescription)
    }

    func markStderrEOF(commandDescription: String) {
        lock.withLock { $0.stderrEOF = true }
        finishIfComplete(commandDescription: commandDescription)
    }

    func markTerminated(exitCode: Int32, commandDescription: String) {
        lock.withLock { $0.exitCode = exitCode }
        finishIfComplete(commandDescription: commandDescription)
    }

    func setTimeoutTask(_ task: Task<Void, Never>) {
        lock.withLock { storage in
            if storage.didResume {
                task.cancel()
            } else {
                storage.timeoutTask = task
            }
        }
    }

    func appendStdout(_ data: Data) {
        lock.withLock { storage in
            storage.stdoutData.append(data)
        }
    }

    func appendStderr(_ data: Data) {
        lock.withLock { storage in
            storage.stderrData.append(data)
        }
    }

    func markCancelled() -> Bool {
        lock.withLock { storage in
            guard !storage.didResume, !storage.didCancel, !storage.didTimeout else {
                return false
            }
            storage.didCancel = true
            return true
        }
    }

    func markTimedOut() -> Bool {
        lock.withLock { storage in
            guard !storage.didResume, !storage.didCancel, !storage.didTimeout else {
                return false
            }
            storage.didTimeout = true
            return true
        }
    }

    func finishWithError(_ error: Error) {
        let (continuation, timeoutTask) = lock.withLock { storage -> (CheckedContinuation<String, Error>?, Task<Void, Never>?) in
            guard !storage.didResume, let cont = storage.continuation else {
                return (nil, nil)
            }
            storage.didResume = true
            storage.continuation = nil
            let task = storage.timeoutTask
            storage.timeoutTask = nil
            return (cont, task)
        }
        timeoutTask?.cancel()
        continuation?.resume(throwing: error)
    }

    private func finishIfComplete(commandDescription: String) {
        let outcome = lock.withLock { storage -> (CheckedContinuation<String, Error>, Task<Void, Never>?, Data, Data, Int32)? in
            guard !storage.didResume, let cont = storage.continuation,
                  storage.stdoutEOF, storage.stderrEOF, let exitCode = storage.exitCode else {
                return nil
            }
            storage.didResume = true
            storage.continuation = nil
            let task = storage.timeoutTask
            storage.timeoutTask = nil
            return (cont, task, storage.stdoutData, storage.stderrData, exitCode)
        }

        guard let (continuation, timeoutTask, stdoutData, stderrData, exitCode) = outcome else {
            return
        }
        timeoutTask?.cancel()

        if exitCode == 0 {
            let output = String(decoding: stdoutData, as: UTF8.self)
            continuation.resume(returning: output)
        } else {
            let stderr = String(decoding: stderrData, as: UTF8.self)
            continuation.resume(
                throwing: CommandError.failed(
                    command: commandDescription,
                    exitCode: exitCode,
                    stderr: stderr
                )
            )
        }
    }
}

private final class StreamState: Sendable {
    private struct Storage: Sendable {
        var stdoutBuffer = Data()
        var stderrBuffer = Data()
        var stderrAll = Data()
        var cancelled = false
    }

    /// Only the stderr tail is kept for error messages; `logs -f` to stderr would otherwise grow forever.
    private static let maxStderrBytes = 64 * 1024

    private let lock = OSAllocatedUnfairLock(initialState: Storage())

    private static func appendCapped(_ data: Data, to buffer: inout Data) {
        buffer.append(data)
        if buffer.count > maxStderrBytes {
            buffer = buffer.suffix(maxStderrBytes)
        }
    }

    var isCancelled: Bool {
        lock.withLock { $0.cancelled }
    }

    var collectedStderr: String {
        lock.withLock { String(decoding: $0.stderrAll, as: UTF8.self) }
    }

    func markCancelled() {
        lock.withLock { $0.cancelled = true }
    }

    func appendStdoutChunk(_ data: Data) -> [String] {
        lock.withLock { storage in
            storage.stdoutBuffer.append(data)
            return Self.extractLines(from: &storage.stdoutBuffer)
        }
    }

    func appendStderrChunk(_ data: Data) -> [String] {
        lock.withLock { storage in
            Self.appendCapped(data, to: &storage.stderrAll)
            storage.stderrBuffer.append(data)
            return Self.extractLines(from: &storage.stderrBuffer)
        }
    }

    func drainRemaining(stdout: Data, stderr: Data) -> [String] {
        lock.withLock { storage in
            if !stdout.isEmpty {
                storage.stdoutBuffer.append(stdout)
            }
            if !stderr.isEmpty {
                Self.appendCapped(stderr, to: &storage.stderrAll)
                storage.stderrBuffer.append(stderr)
            }

            var lines = Self.extractLines(from: &storage.stdoutBuffer)
            lines.append(contentsOf: Self.extractLines(from: &storage.stderrBuffer))

            if !storage.stdoutBuffer.isEmpty {
                let tail = String(decoding: storage.stdoutBuffer, as: UTF8.self)
                    .trimmingCharacters(in: .newlines)
                if !tail.isEmpty {
                    lines.append(tail)
                }
                storage.stdoutBuffer.removeAll(keepingCapacity: false)
            }

            if !storage.stderrBuffer.isEmpty {
                let tail = String(decoding: storage.stderrBuffer, as: UTF8.self)
                    .trimmingCharacters(in: .newlines)
                if !tail.isEmpty {
                    lines.append(tail)
                }
                storage.stderrBuffer.removeAll(keepingCapacity: false)
            }

            return lines
        }
    }

    /// Splits accumulated bytes on `\n` or `\r` so CLI progress lines stream immediately.
    private static func extractLines(from buffer: inout Data) -> [String] {
        var lines: [String] = []
        var lineStart = buffer.startIndex

        var index = buffer.startIndex
        while index < buffer.endIndex {
            let byte = buffer[index]
            if byte == 0x0A || byte == 0x0D { // \n or \r
                if index > lineStart {
                    let slice = buffer[lineStart..<index]
                    let line = String(decoding: slice, as: UTF8.self)
                    if !line.isEmpty {
                        lines.append(line)
                    }
                }
                lineStart = buffer.index(after: index)
            }
            index = buffer.index(after: index)
        }

        if lineStart > buffer.startIndex {
            buffer.removeSubrange(buffer.startIndex..<lineStart)
        }
        return lines
    }
}
