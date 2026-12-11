import Foundation
import ServiceManagement

/// Wraps `SMAppService.mainApp` to query and toggle Launch at Login.
@MainActor
struct LaunchAtLoginManager {
    init() {}

    var isEnabled: Bool {
        SMAppService.mainApp.status == .enabled
    }

    func setEnabled(_ enabled: Bool) throws {
        if enabled {
            if SMAppService.mainApp.status != .enabled {
                try SMAppService.mainApp.register()
            }
        } else {
            switch SMAppService.mainApp.status {
            case .enabled, .requiresApproval:
                try SMAppService.mainApp.unregister()
            case .notRegistered, .notFound:
                break
            @unknown default:
                try SMAppService.mainApp.unregister()
            }
        }
    }
}
