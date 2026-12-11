import Foundation

/// Errors emitted when locating or executing external CLI binaries.
enum CommandError: Error, LocalizedError, Equatable, Sendable {
    case binaryNotFound(name: String, searchedPaths: [String])
    case failed(command: String, exitCode: Int32, stderr: String)
    case timedOut(command: String, seconds: TimeInterval)
    case cancelled(command: String)
    case launchFailed(command: String, underlying: String)
    case invalidOutput(detail: String)

    var errorDescription: String? {
        switch self {
        case .binaryNotFound(let name, let searchedPaths):
            let paths = searchedPaths.joined(separator: ", ")
            return "Could not find '\(name)' executable. Searched: \(paths)"
        case .failed(let command, let exitCode, let stderr):
            let trimmed = stderr.trimmingCharacters(in: .whitespacesAndNewlines)
            if trimmed.isEmpty {
                return "Command '\(command)' failed with exit code \(exitCode)."
            }
            return "Command '\(command)' failed (exit \(exitCode)): \(trimmed)"
        case .timedOut(let command, let seconds):
            return "Command '\(command)' timed out after \(Int(seconds))s."
        case .cancelled(let command):
            return "Command '\(command)' was cancelled."
        case .launchFailed(let command, let underlying):
            return "Failed to launch '\(command)': \(underlying)"
        case .invalidOutput(let detail):
            return "Invalid command output: \(detail)"
        }
    }
}
