import SwiftUI

extension ProfileStore.ProfileTab: ColimaTabItem {
    var title: String { rawValue }

    var systemImage: String {
        switch self {
        case .overview: "gauge.with.dots.needle.33percent"
        case .config: "doc.text"
        case .logs: "terminal"
        }
    }
}

/// Profile detail workspace featuring an ambient Sapphire hero header, lifecycle controls, and Overview / Config / Logs tabs.
struct ProfileDetailView: View {
    let profile: ColimaProfile
    @Bindable var store: ProfileStore

    @State private var pendingDeleteConfirmation: DestructiveConfirmation?

    private var isInFlight: Bool {
        store.isInFlight(profile.name)
    }

    private var status: ColimaStatus? {
        store.statusByProfile[profile.name]
    }

    private var logLineCount: Int {
        store.logsByProfile[profile.name]?.count ?? 0
    }

    private var headerChips: [(icon: String, text: String)] {
        var chips: [(String, String)] = []
        if let runtime = status?.runtime ?? profile.runtime, !runtime.isEmpty {
            chips.append(("shippingbox", runtime))
        }
        if let arch = status?.arch ?? profile.arch, !arch.isEmpty {
            chips.append(("cpu", arch))
        }
        if let mountType = status?.mountType, !mountType.isEmpty {
            chips.append(("bolt.horizontal", mountType))
        }
        chips.append(("network", profile.dockerContextName))
        return chips
    }

    private var heroGlowColor: Color {
        switch profile.status {
        case .running: ColimaTheme.heroGlowRunning
        case .broken: ColimaTheme.heroGlowBroken
        case .stopped, .unknown: ColimaTheme.heroGlowIdle
        }
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            ColimaWorkspaceHeader(
                title: profile.name,
                systemImage: "server.rack",
                tint: profile.isRunning ? ColimaTheme.runningDot : ColimaTheme.accent,
                glowColor: heroGlowColor,
                badges: {
                    ProfileStatusBadge(status: profile.status)
                },
                actions: {
                    HStack(spacing: 8) {
                        if isInFlight {
                            ProgressView()
                                .controlSize(.small)
                                .padding(.trailing, 2)
                        }

                        Button {
                            store.openShell(for: profile.name)
                        } label: {
                            Label("Open shell", systemImage: "terminal")
                        }
                        .buttonStyle(ColimaSecondaryButtonStyle())
                        .disabled(!profile.isRunning || isInFlight)

                        if profile.isRunning {
                            Button {
                                store.selectedProfileTab = .logs
                                Task { await store.restart(profile: profile.name) }
                            } label: {
                                Label("Restart", systemImage: "arrow.triangle.2.circlepath")
                            }
                            .buttonStyle(ColimaSecondaryButtonStyle())
                            .disabled(isInFlight)

                            Button {
                                Task { await store.stop(profile: profile.name) }
                            } label: {
                                Label("Stop", systemImage: "stop.fill")
                            }
                            .buttonStyle(ColimaDestructiveButtonStyle(prominent: false))
                            .disabled(isInFlight)
                        } else {
                            Button {
                                store.selectedProfileTab = .logs
                                Task { await store.start(profile: profile.name) }
                            } label: {
                                Label("Start VM", systemImage: "play.fill")
                            }
                            .buttonStyle(ColimaPrimaryButtonStyle())
                            .disabled(isInFlight)
                        }

                        ColimaIconButton(
                            systemName: "trash",
                            size: 32,
                            filled: true,
                            isDestructive: true,
                            accessibilityLabel: "Delete profile \(profile.name)"
                        ) {
                            pendingDeleteConfirmation = .strong(
                                title: "Delete profile '\(profile.name)'?",
                                message: "This permanently deletes the Colima VM, containers, images, and disk data for '\(profile.name)'. This action cannot be undone.",
                                requiredText: profile.name,
                                confirmLabel: "Delete Profile"
                            )
                        }
                        .disabled(isInFlight)
                    }
                },
                bottomBar: {
                    HStack(spacing: 12) {
                        ColimaTabBar(
                            tabs: ProfileStore.ProfileTab.allCases,
                            selection: $store.selectedProfileTab,
                            liveIndicatorTab: isInFlight ? .logs : nil,
                            badgeText: { tab in
                                if tab == .logs && logLineCount > 0 {
                                    return "\(logLineCount)"
                                }
                                return nil
                            }
                        )

                        Spacer(minLength: 8)

                        ScrollView(.horizontal, showsIndicators: false) {
                            HStack(spacing: 6) {
                                ForEach(headerChips, id: \.text) { chip in
                                    ColimaMetaChip(text: chip.text, systemImage: chip.icon, monospaced: true)
                                }
                            }
                        }
                    }
                }
            )

            Divider()

            Group {
                switch store.selectedProfileTab {
                case .overview:
                    ProfileOverviewTab(profile: profile, store: store)
                case .config:
                    ProfileConfigTab(profile: profile, store: store)
                case .logs:
                    ProfileLogsTab(profile: profile, store: store)
                }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
        }
        .sheet(item: $pendingDeleteConfirmation) { confirmation in
            ConfirmDestructiveSheet(
                confirmation: confirmation,
                onConfirm: {
                    pendingDeleteConfirmation = nil
                    Task { await store.delete(profile: profile.name) }
                },
                onCancel: {
                    pendingDeleteConfirmation = nil
                }
            )
        }
    }
}
