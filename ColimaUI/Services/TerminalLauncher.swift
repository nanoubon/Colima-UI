import Foundation

/// Errors thrown when compiling or executing an AppleScript via `TerminalLauncher`.
enum TerminalLaunchError: Error, LocalizedError, Equatable, Sendable {
    case initializationFailed
    case executionFailed(message: String, errorNumber: Int?)

    var errorDescription: String? {
        switch self {
        case .initializationFailed:
            return "Could not initialize AppleScript."
        case .executionFailed(let message, let errorNumber):
            if let errorNumber {
                return "AppleScript failed (\(errorNumber)): \(message)"
            }
            return "AppleScript failed: \(message)"
        }
    }
}

/// Runs generated AppleScript snippets against Terminal.app on the main actor.
enum TerminalLauncher {
    @MainActor
    static func runAppleScript(_ script: String) throws {
        guard let appleScript = NSAppleScript(source: script) else {
            throw TerminalLaunchError.initializationFailed
        }

        var errorInfo: NSDictionary?
        appleScript.executeAndReturnError(&errorInfo)

        if let errorInfo {
            let message = (errorInfo[NSAppleScript.errorMessage] as? String)
                ?? (errorInfo[NSAppleScript.errorBriefMessage] as? String)
                ?? "Unknown AppleScript execution error."
            let number = errorInfo[NSAppleScript.errorNumber] as? Int
            throw TerminalLaunchError.executionFailed(message: message, errorNumber: number)
        }
    }
}
