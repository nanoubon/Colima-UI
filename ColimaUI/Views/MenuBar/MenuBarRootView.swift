import AppKit
import SwiftUI

/// Menu bar control center popover (360x600).
struct MenuBarRootView: View {
    @Bindable var store: ProfileStore
    @Bindable var settings: AppSettings
    @Environment(\.openWindow) private var openWindow

    private let host = HostCapabilities.current

    private var selectedDockerContext: Binding<String> {
        Binding(
            get: {
                store.dockerContexts.first(where: \.current)?.name ?? ""
            },
            set: { newValue in
                guard !newValue.isEmpty else { return }
                Task { await store.selectDockerContext(newValue) }
            }
        )
    }

    var body: some View {
        Group {
            if store.isColimaMissing {
                OnboardingView(store: store, settings: settings)
            } else {
                contentView
            }
        }
        .frame(width: 360, height: 600)
        .background(ColimaTheme.canvasBackground)
        .onAppear {
            store.setMenuBarVisible(true)
        }
        .onDisappear {
            store.setMenuBarVisible(false)
        }
    }

    private var contentView: some View {
        VStack(alignment: .leading, spacing: 0) {
            header
                .padding(.horizontal, 16)
                .padding(.vertical, 12)
                .background(
                    ZStack(alignment: .topLeading) {
                        ColimaTheme.surface
                        RadialGradient(
                            colors: [
                                (store.runningCount > 0 ? ColimaTheme.heroGlowRunning : ColimaTheme.heroGlowIdle),
                                .clear,
                            ],
                            center: .topLeading,
                            startRadius: 5,
                            endRadius: 220
                        )
                    }
                )

            Divider()

            if let error = store.lastError {
                ErrorBannerView(message: error) {
                    store.dismissError()
                }
                .padding(.horizontal, 14)
                .padding(.top, 10)
            }

            if store.profiles.isEmpty {
                ColimaEmptyStateView(
                    title: "No profiles yet",
                    message: "Create a Colima profile to manage Linux VMs and containers.",
                    systemImage: "shippingbox"
                ) {
                    Button {
                        openMainWindowAndShowNewProfile()
                    } label: {
                        Label("Create profile", systemImage: "plus")
                    }
                    .buttonStyle(ColimaPrimaryButtonStyle())
                }
            } else {
                ScrollView {
                    LazyVStack(spacing: 10) {
                        ForEach(store.profiles) { profile in
                            ProfilePopoverCard(profile: profile, store: store)
                        }
                    }
                    .padding(14)
                }
            }

            Divider()

            footer
                .padding(.horizontal, 14)
                .padding(.vertical, 12)
                .background(ColimaTheme.surface)
        }
    }

    private var header: some View {
        HStack(spacing: 10) {
            ColimaBrandMark(size: 34)

            VStack(alignment: .leading, spacing: 3) {
                HStack(spacing: 6) {
                    Text("Colima UI")
                        .font(.system(.headline, design: .rounded).weight(.bold))

                    if store.runningCount > 0 {
                        Text("\(store.runningCount) active")
                            .font(.caption2.weight(.semibold))
                            .foregroundStyle(ColimaTheme.runningText)
                            .padding(.horizontal, 7)
                            .padding(.vertical, 2)
                            .background(Capsule().fill(ColimaTheme.runningFill))
                    }
                }

                Text("\(store.profiles.count) VM\(store.profiles.count == 1 ? "" : "s") · \(host.cpuCount)C · \(host.memoryGB) GB")
                    .font(.caption.monospacedDigit())
                    .foregroundStyle(.secondary)
            }

            Spacer(minLength: 4)

            ColimaIconButton(
                systemName: settings.appearanceMode.systemImage,
                size: 28,
                tint: ColimaTheme.accent,
                accessibilityLabel: "Cycle appearance mode (\(settings.appearanceMode.rawValue))"
            ) {
                cycleAppearanceMode()
            }

            ColimaIconButton(
                systemName: "arrow.clockwise",
                size: 28,
                accessibilityLabel: "Refresh profiles"
            ) {
                Task { await store.refresh() }
            }
        }
    }

    private var footer: some View {
        VStack(alignment: .leading, spacing: 10) {
            if !store.dockerContexts.isEmpty {
                HStack(spacing: 8) {
                    Image(systemName: "network")
                        .font(.caption.weight(.semibold))
                        .foregroundStyle(ColimaTheme.accent)
                        .accessibilityHidden(true)

                    Text("Docker context")
                        .font(.caption.weight(.medium))
                        .foregroundStyle(.secondary)

                    Spacer()

                    Picker("Docker context", selection: selectedDockerContext) {
                        ForEach(store.dockerContexts) { context in
                            Text(context.name).tag(context.name)
                        }
                    }
                    .labelsHidden()
                    .controlSize(.small)
                    .frame(maxWidth: 165)
                }
                .padding(.horizontal, 10)
                .padding(.vertical, 6)
                .background(
                    RoundedRectangle(cornerRadius: 8, style: .continuous)
                        .fill(ColimaTheme.surfaceInset)
                )
                .overlay(
                    RoundedRectangle(cornerRadius: 8, style: .continuous)
                        .strokeBorder(ColimaTheme.border, lineWidth: 1)
                )
            }

            HStack(spacing: 8) {
                Button {
                    openMainWindowAndShowNewProfile()
                } label: {
                    Label("New profile…", systemImage: "plus")
                }
                .buttonStyle(ColimaSecondaryButtonStyle(compact: true))

                Spacer()

                Button {
                    openWindow(id: "main")
                    NSApp.activate(ignoringOtherApps: true)
                } label: {
                    Label("Open window", systemImage: "macwindow")
                }
                .buttonStyle(ColimaPrimaryButtonStyle(compact: true))

                ColimaIconButton(
                    systemName: "power",
                    size: 28,
                    accessibilityLabel: "Quit Colima UI"
                ) {
                    NSApp.terminate(nil)
                }
            }
        }
    }

    private func cycleAppearanceMode() {
        let modes = ColimaAppearanceMode.allCases
        guard let idx = modes.firstIndex(of: settings.appearanceMode) else {
            settings.appearanceMode = .dark
            return
        }
        settings.appearanceMode = modes[(idx + 1) % modes.count]
    }

    private func openMainWindowAndShowNewProfile() {
        store.showNewProfileSheet = true
        openWindow(id: "main")
        NSApp.activate(ignoringOtherApps: true)
    }
}

/// Adaptive Light/Dark semantic status badge with crisp strokeBorder.
struct ProfileStatusBadge: View {
    let status: ProfileStatus

    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        HStack(spacing: 5) {
            ZStack {
                if status == .running && !reduceMotion {
                    Circle()
                        .fill(dotColor.opacity(0.32))
                        .frame(width: 11, height: 11)
                }
                Circle()
                    .fill(dotColor)
                    .frame(width: 7, height: 7)
            }
            .frame(width: 11, height: 11)
            .accessibilityHidden(true)

            Text(status.rawValue)
                .font(.caption2.weight(.semibold))
                .foregroundStyle(textColor)
        }
        .fixedSize(horizontal: true, vertical: false)
        .padding(.horizontal, 8)
        .padding(.vertical, 3)
        .background(Capsule().fill(fillColor))
        .overlay(Capsule().strokeBorder(dotColor.opacity(0.28), lineWidth: 1))
    }

    private var dotColor: Color {
        switch status {
        case .running: ColimaTheme.runningDot
        case .stopped, .unknown: ColimaTheme.stoppedDot
        case .broken: ColimaTheme.destructive
        }
    }

    private var textColor: Color {
        switch status {
        case .running: ColimaTheme.runningText
        case .stopped, .unknown: ColimaTheme.stoppedText
        case .broken: ColimaTheme.destructive
        }
    }

    private var fillColor: Color {
        switch status {
        case .running: ColimaTheme.runningFill
        case .stopped, .unknown: ColimaTheme.stoppedFill
        case .broken: ColimaTheme.destructiveFill
        }
    }
}

/// Shared error banner with Copy Error and Dismiss controls.
struct ErrorBannerView: View {
    let message: String
    let onDismiss: () -> Void

    var body: some View {
        ColimaNoticeBanner(
            kind: .error,
            message: message,
            showCopy: true,
            copyAccessibilityLabel: "Copy error",
            onDismiss: onDismiss,
            dismissAccessibilityLabel: "Dismiss error"
        )
    }
}
