import AppKit
import Foundation
import Observation
import SwiftUI

/// User-selectable color appearance mode for Colima UI windows and menu bar popover.
enum ColimaAppearanceMode: String, CaseIterable, Identifiable, Sendable {
    case dark = "Dark"
    case light = "Light"
    case system = "System"

    var id: String { rawValue }

    var systemImage: String {
        switch self {
        case .dark: "moon.stars.fill"
        case .light: "sun.max.fill"
        case .system: "circle.lefthalf.filled"
        }
    }

    var preferredColorScheme: ColorScheme? {
        switch self {
        case .dark: .dark
        case .light: .light
        case .system: nil
        }
    }

    var nsAppearance: NSAppearance? {
        switch self {
        case .dark: NSAppearance(named: .darkAqua)
        case .light: NSAppearance(named: .aqua)
        case .system: nil
        }
    }
}

/// Stores user-configurable application settings such as CLI binary paths, Launch at Login, and appearance mode.
@Observable
@MainActor
final class AppSettings {
    private static let appearanceModeKey = "colima.appearanceMode"

    var colimaPathOverride: String {
        didSet {
            defaults.set(colimaPathOverride, forKey: BinaryKind.colima.userDefaultsKey)
        }
    }

    var dockerPathOverride: String {
        didSet {
            defaults.set(dockerPathOverride, forKey: BinaryKind.docker.userDefaultsKey)
        }
    }

    var launchAtLogin: Bool {
        didSet {
            guard !isSyncingLaunchAtLogin else { return }
            applyLaunchAtLogin(launchAtLogin)
        }
    }

    var appearanceMode: ColimaAppearanceMode {
        didSet {
            defaults.set(appearanceMode.rawValue, forKey: Self.appearanceModeKey)
            applyAppearance()
        }
    }

    private(set) var launchAtLoginError: String?

    private let defaults: UserDefaults
    private let launchAtLoginManager: LaunchAtLoginManager
    private var isSyncingLaunchAtLogin = false

    init(
        defaults: UserDefaults = .standard,
        launchAtLoginManager: LaunchAtLoginManager = LaunchAtLoginManager()
    ) {
        self.defaults = defaults
        self.launchAtLoginManager = launchAtLoginManager
        self.colimaPathOverride = defaults.string(forKey: BinaryKind.colima.userDefaultsKey) ?? ""
        self.dockerPathOverride = defaults.string(forKey: BinaryKind.docker.userDefaultsKey) ?? ""
        if let rawAppearance = defaults.string(forKey: Self.appearanceModeKey),
           let parsed = ColimaAppearanceMode(rawValue: rawAppearance) {
            self.appearanceMode = parsed
        } else {
            self.appearanceMode = .dark
        }
        self.launchAtLogin = launchAtLoginManager.isEnabled
    }

    func applyAppearance() {
        guard ProcessInfo.processInfo.environment["XCTestConfigurationFilePath"] == nil else { return }
        NSApp?.appearance = appearanceMode.nsAppearance
    }

    func refreshLaunchAtLoginStatus() {
        isSyncingLaunchAtLogin = true
        launchAtLogin = launchAtLoginManager.isEnabled
        isSyncingLaunchAtLogin = false
    }

    func dismissLaunchAtLoginError() {
        launchAtLoginError = nil
    }

    private func applyLaunchAtLogin(_ enabled: Bool) {
        do {
            try launchAtLoginManager.setEnabled(enabled)
            launchAtLoginError = nil
            refreshLaunchAtLoginStatus()
        } catch {
            launchAtLoginError = error.localizedDescription
            AppLogger.ui.error("Failed to update Launch at Login: \(error.localizedDescription, privacy: .public)")
            refreshLaunchAtLoginStatus()
        }
    }
}
