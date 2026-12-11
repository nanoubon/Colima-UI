import AppKit

@MainActor
final class AppDelegate: NSObject, NSApplicationDelegate {
    /// Registered by `ColimaUIApp` to report whether any profile, container, or image operation is active.
    var hasActiveActions: (() -> Bool)?

    func applicationDidFinishLaunching(_ notification: Notification) {
        AppLogger.ui.info("Colima UI launched")
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool {
        false
    }

    func applicationShouldTerminate(_ sender: NSApplication) -> NSApplication.TerminateReply {
        guard hasActiveActions?() == true else {
            return .terminateNow
        }

        NSApp.activate(ignoringOtherApps: true)

        let alert = NSAlert()
        alert.messageText = "Operations Still Running"
        alert.informativeText = "One or more Colima, container, or image operations are currently in progress. Keep Colima UI running in the background to let them finish, or quit anyway?"
        alert.alertStyle = .warning

        let continueButton = alert.addButton(withTitle: "Continue in Background")
        continueButton.keyEquivalent = "\r"

        let quitButton = alert.addButton(withTitle: "Quit Anyway")
        quitButton.hasDestructiveAction = true

        let response = alert.runModal()
        switch response {
        case .alertFirstButtonReturn:
            AppLogger.ui.info("Termination cancelled by user to continue active operations")
            return .terminateCancel
        default:
            AppLogger.ui.info("User chose to quit despite active operations")
            return .terminateNow
        }
    }
}
