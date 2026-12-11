import AppKit
import SwiftUI

@main
struct ColimaUIApp: App {
    @NSApplicationDelegateAdaptor(AppDelegate.self) private var appDelegate
    @Environment(\.openWindow) private var openWindow

    @State private var settings = AppSettings()
    @State private var profileStore = ProfileStore()
    @State private var containerStore = ContainerStore()
    @State private var imageStore = ImageStore()

    private static var isRunningTests: Bool {
        ProcessInfo.processInfo.environment["XCTestConfigurationFilePath"] != nil
    }

    var body: some Scene {
        Window("Colima UI", id: "main") {
            MainWindowView(
                store: profileStore,
                settings: settings,
                containerStore: containerStore,
                imageStore: imageStore
            )
            .preferredColorScheme(settings.appearanceMode.preferredColorScheme)
            .onAppear {
                settings.applyAppearance()
                registerQuitGuard()
            }
            .task {
                registerQuitGuard()
                guard !Self.isRunningTests else { return }
                await profileStore.refresh()
            }
        }
        .defaultSize(width: 1180, height: 760)
        .windowStyle(.hiddenTitleBar)
        .commands {
            CommandGroup(replacing: .newItem) {
                Button("New Profile…") {
                    openNewProfile()
                }
                .keyboardShortcut("n", modifiers: .command)
            }

            CommandMenu("Colima") {
                Button("Refresh") {
                    refreshAll()
                }
                .keyboardShortcut("r", modifiers: .command)

                Button("Show Logs") {
                    openLogs()
                }
                .keyboardShortcut("l", modifiers: .command)
                .disabled(profileStore.profiles.isEmpty)
            }
        }

        MenuBarExtra("Colima", systemImage: "shippingbox") {
            MenuBarRootView(store: profileStore, settings: settings)
                .preferredColorScheme(settings.appearanceMode.preferredColorScheme)
                .task {
                    registerQuitGuard()
                    guard !Self.isRunningTests else { return }
                    await profileStore.refresh()
                }
        }
        .menuBarExtraStyle(.window)

        Settings {
            AppSettingsView(store: profileStore, settings: settings)
                .preferredColorScheme(settings.appearanceMode.preferredColorScheme)
        }
    }

    @MainActor
    private func registerQuitGuard() {
        let profileStore = self.profileStore
        let containerStore = self.containerStore
        let imageStore = self.imageStore
        appDelegate.hasActiveActions = {
            profileStore.hasActiveActions
                || containerStore.hasActiveActions
                || imageStore.hasActiveActions
        }
    }

    @MainActor
    private func openNewProfile() {
        profileStore.showNewProfileSheet = true
        openWindow(id: "main")
        NSApp.activate(ignoringOtherApps: true)
    }

    @MainActor
    private func refreshAll() {
        Task {
            await profileStore.refresh()
            if containerStore.activeProfileName != nil {
                await containerStore.refresh()
            }
            if imageStore.activeProfileName != nil {
                await imageStore.refresh(activeContainerImages: containerStore.activeContainerImages)
            }
        }
    }

    @MainActor
    private func openLogs() {
        if let targetProfile = profileStore.sidebarSelection?.profileName ?? profileStore.profiles.first?.name {
            profileStore.sidebarSelection = .overview(targetProfile)
        }
        profileStore.selectedProfileTab = .logs
        openWindow(id: "main")
        NSApp.activate(ignoringOtherApps: true)
    }
}

private struct AppSettingsView: View {
    @Bindable var store: ProfileStore
    @Bindable var settings: AppSettings

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            HStack(spacing: 12) {
                ColimaBrandMark(size: 42)
                VStack(alignment: .leading, spacing: 3) {
                    HStack(spacing: 8) {
                        Text("Colima UI")
                            .font(.system(.headline, design: .rounded).weight(.bold))
                        ColimaMetaChip(text: "v0.1.0", monospaced: true, tint: ColimaTheme.accent)
                    }
                    Text("Native Apple Silicon container & VM manager")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }
                Spacer()
            }
            .padding(.horizontal, 20)
            .padding(.vertical, 16)
            .background(ColimaTheme.surface)

            Divider()

            ScrollView {
                VStack(alignment: .leading, spacing: 14) {
                    ColimaCard(padding: 14) {
                        VStack(alignment: .leading, spacing: 12) {
                            ColimaSectionHeader("Appearance", systemImage: "paintbrush.pointed.fill")

                            ColimaSegmentedControl(
                                items: ColimaAppearanceMode.allCases,
                                selection: $settings.appearanceMode,
                                title: { $0.rawValue },
                                icon: { $0.systemImage }
                            )
                        }
                    }

                    ColimaCard(padding: 14) {
                        VStack(alignment: .leading, spacing: 12) {
                            ColimaSectionHeader("Startup", systemImage: "power")

                            HStack {
                                VStack(alignment: .leading, spacing: 2) {
                                    Text("Launch Colima UI at login")
                                        .font(.subheadline.weight(.medium))
                                    Text("Keep your menu bar control center ready automatically.")
                                        .font(.caption)
                                        .foregroundStyle(.secondary)
                                }
                                Spacer()
                                Toggle("Launch Colima UI at login", isOn: $settings.launchAtLogin)
                                    .labelsHidden()
                                    .toggleStyle(.switch)
                                    .tint(ColimaTheme.accent)
                            }

                            if let error = settings.launchAtLoginError {
                                ColimaNoticeBanner(
                                    kind: .error,
                                    message: error,
                                    onDismiss: { settings.dismissLaunchAtLoginError() },
                                    dismissAccessibilityLabel: "Dismiss launch at login error"
                                )
                            }
                        }
                    }

                    ColimaCard(padding: 14) {
                        VStack(alignment: .leading, spacing: 12) {
                            ColimaSectionHeader("CLI Binaries", systemImage: "terminal")

                            VStack(alignment: .leading, spacing: 6) {
                                Text("colima path override")
                                    .font(.caption.weight(.medium))
                                    .foregroundStyle(.secondary)
                                ColimaTextField(
                                    placeholder: "/opt/homebrew/bin/colima",
                                    text: $settings.colimaPathOverride,
                                    systemImage: "terminal",
                                    monospaced: true
                                )
                            }

                            VStack(alignment: .leading, spacing: 6) {
                                Text("docker path override")
                                    .font(.caption.weight(.medium))
                                    .foregroundStyle(.secondary)
                                ColimaTextField(
                                    placeholder: "/opt/homebrew/bin/docker",
                                    text: $settings.dockerPathOverride,
                                    systemImage: "shippingbox",
                                    monospaced: true
                                )
                            }

                            HStack {
                                Text("Leave blank to resolve from Homebrew paths.")
                                    .font(.caption)
                                    .foregroundStyle(.secondary)
                                Spacer()
                                Button {
                                    Task { await store.refresh() }
                                } label: {
                                    Label("Re-check Binaries", systemImage: "arrow.clockwise")
                                }
                                .buttonStyle(ColimaSecondaryButtonStyle(compact: true))
                            }
                        }
                    }
                }
                .padding(18)
            }
            .background(ColimaTheme.canvasBackground)
        }
        .frame(width: 520, height: 480)
        .onAppear {
            settings.refreshLaunchAtLoginStatus()
        }
    }
}
