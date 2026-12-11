import SwiftUI

/// Main application window featuring a full-bleed Sapphire Command Rail and floating workspace island.
struct MainWindowView: View {
    @Bindable var store: ProfileStore
    @Bindable var settings: AppSettings
    @Bindable var containerStore: ContainerStore
    @Bindable var imageStore: ImageStore

    private let host = HostCapabilities.current

    @MainActor
    init(
        store: ProfileStore,
        settings: AppSettings,
        containerStore: ContainerStore? = nil,
        imageStore: ImageStore? = nil
    ) {
        self.store = store
        self.settings = settings
        self.containerStore = containerStore ?? ContainerStore()
        self.imageStore = imageStore ?? ImageStore()
    }

    private var selectedProfile: ColimaProfile? {
        guard let selection = store.sidebarSelection else {
            return store.profiles.first
        }
        return store.profiles.first(where: { $0.name == selection.profileName }) ?? store.profiles.first
    }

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
        ZStack(alignment: .topLeading) {
            ColimaTheme.shellBackground
                .ignoresSafeArea()

            RadialGradient(
                colors: [ColimaTheme.accent.opacity(0.11), .clear],
                center: .topLeading,
                startRadius: 10,
                endRadius: 420
            )
            .ignoresSafeArea()

            Group {
                if store.isColimaMissing {
                    OnboardingView(store: store, settings: settings)
                        .frame(maxWidth: .infinity, maxHeight: .infinity)
                        .background(ColimaTheme.canvasBackground)
                        .clipShape(RoundedRectangle(cornerRadius: 16, style: .continuous))
                        .overlay(
                            RoundedRectangle(cornerRadius: 16, style: .continuous)
                                .strokeBorder(ColimaTheme.borderStrong, lineWidth: 1)
                        )
                        .padding(10)
                } else {
                    HStack(spacing: 0) {
                        sidebarContent
                            .frame(width: 268)

                        detailContent
                            .frame(maxWidth: .infinity, maxHeight: .infinity)
                            .background(ColimaTheme.canvasBackground)
                            .clipShape(RoundedRectangle(cornerRadius: 16, style: .continuous))
                            .overlay(
                                RoundedRectangle(cornerRadius: 16, style: .continuous)
                                    .strokeBorder(ColimaTheme.borderStrong, lineWidth: 1)
                            )
                            .shadow(color: Color.black.opacity(0.24), radius: 14, x: 0, y: 4)
                            .padding(.top, 10)
                            .padding(.bottom, 10)
                            .padding(.trailing, 10)
                    }
                }
            }
            .ignoresSafeArea(.container, edges: .top)
        }
        .background(WindowChromeModifier())
        .frame(minWidth: 1080, minHeight: 680)
        .sheet(isPresented: $store.showNewProfileSheet) {
            NewProfileSheet(store: store)
        }
        .onAppear {
            store.setMainWindowVisible(true)
            ensureValidSelection()
            syncEngineStores()
        }
        .onDisappear {
            store.setMainWindowVisible(false)
        }
        .onChange(of: store.profiles) { _, _ in
            ensureValidSelection()
            syncEngineStores()
        }
        .onChange(of: store.sidebarSelection) { _, _ in
            syncEngineStores()
        }
    }

    // MARK: - Command Rail Sidebar

    private var sidebarContent: some View {
        VStack(alignment: .leading, spacing: 0) {
            brandHeader
                .padding(.horizontal, 14)
                .padding(.top, 38)
                .padding(.bottom, 14)

            HStack(spacing: 6) {
                Text("Virtual Machines")
                    .font(.caption2.weight(.bold))
                    .foregroundStyle(.secondary)
                    .textCase(.uppercase)
                    .tracking(0.8)

                Spacer()

                Button {
                    store.showNewProfileSheet = true
                } label: {
                    HStack(spacing: 4) {
                        Image(systemName: "plus")
                            .font(.system(size: 10, weight: .bold))
                        Text("New")
                            .font(.caption2.weight(.semibold))
                    }
                    .foregroundStyle(ColimaTheme.accent)
                    .padding(.horizontal, 8)
                    .padding(.vertical, 3)
                    .background(Capsule().fill(ColimaTheme.accent.opacity(0.14)))
                    .overlay(Capsule().strokeBorder(ColimaTheme.accent.opacity(0.28), lineWidth: 1))
                }
                .buttonStyle(.plain)
                .accessibilityLabel("Create new profile")
            }
            .padding(.horizontal, 16)
            .padding(.bottom, 8)

            ScrollView {
                LazyVStack(alignment: .leading, spacing: 10) {
                    ForEach(store.profiles) { profile in
                        sidebarProfileCard(profile)
                    }
                }
                .padding(.horizontal, 12)
                .padding(.bottom, 12)
            }

            Spacer(minLength: 0)

            bottomSystemDock
                .padding(.horizontal, 12)
                .padding(.bottom, 12)
        }
    }

    private var brandHeader: some View {
        HStack(spacing: 10) {
            ColimaBrandMark(size: 34)

            VStack(alignment: .leading, spacing: 3) {
                Text("Colima UI")
                    .font(.system(.headline, design: .rounded).weight(.bold))
                    .lineLimit(1)

                HStack(spacing: 5) {
                    Circle()
                        .fill(store.runningCount > 0 ? ColimaTheme.runningDot : ColimaTheme.stoppedDot)
                        .frame(width: 6, height: 6)
                        .accessibilityHidden(true)

                    Text(store.runningCount > 0 ? "\(store.runningCount) Active" : "Idle")
                        .font(.caption2.weight(.semibold))
                        .foregroundStyle(store.runningCount > 0 ? ColimaTheme.runningText : .secondary)
                }
                .padding(.horizontal, 7)
                .padding(.vertical, 2)
                .background(
                    Capsule().fill(store.runningCount > 0 ? ColimaTheme.runningFill : ColimaTheme.stoppedFill)
                )
            }

            Spacer()

            ColimaIconButton(
                systemName: "arrow.clockwise",
                size: 28,
                tint: .secondary,
                accessibilityLabel: "Refresh profiles"
            ) {
                Task { await store.refresh() }
            }
        }
    }

    private func sidebarProfileCard(_ profile: ColimaProfile) -> some View {
        let isCurrentProfile = selectedProfile?.id == profile.id
        let isInFlight = store.isInFlight(profile.name)

        return VStack(alignment: .leading, spacing: 8) {
            HStack(spacing: 8) {
                Circle()
                    .fill(statusDotColor(for: profile.status))
                    .frame(width: 7, height: 7)
                    .shadow(color: profile.isRunning ? ColimaTheme.runningDot.opacity(0.65) : .clear, radius: 5)
                    .accessibilityHidden(true)

                VStack(alignment: .leading, spacing: 2) {
                    HStack(spacing: 6) {
                        Text(profile.name)
                            .font(.subheadline.weight(.semibold))
                            .foregroundStyle(.primary)
                            .lineLimit(1)

                        if let runtime = profile.runtime, !runtime.isEmpty {
                            Text(runtime)
                                .font(.system(.caption2, design: .monospaced).weight(.medium))
                                .foregroundStyle(.secondary)
                                .padding(.horizontal, 5)
                                .padding(.vertical, 1)
                                .background(
                                    RoundedRectangle(cornerRadius: 4, style: .continuous)
                                        .fill(ColimaTheme.surfaceInset)
                                )
                        }
                    }

                    let summary = hardwareSummary(for: profile)
                    if !summary.isEmpty {
                        Text(summary)
                            .font(.caption2.monospacedDigit())
                            .foregroundStyle(.secondary)
                            .lineLimit(1)
                    }
                }

                Spacer(minLength: 4)

                if isInFlight {
                    ProgressView()
                        .controlSize(.small)
                        .frame(width: 26, height: 26)
                } else if profile.isRunning {
                    ColimaIconButton(
                        systemName: "stop.fill",
                        size: 26,
                        tint: ColimaTheme.destructive,
                        filled: true,
                        isDestructive: true,
                        accessibilityLabel: "Stop \(profile.name)"
                    ) {
                        Task { await store.stop(profile: profile.name) }
                    }
                } else {
                    ColimaIconButton(
                        systemName: "play.fill",
                        size: 26,
                        tint: ColimaTheme.accent,
                        filled: true,
                        accessibilityLabel: "Start \(profile.name)"
                    ) {
                        store.sidebarSelection = .overview(profile.name)
                        store.selectedProfileTab = .logs
                        Task { await store.start(profile: profile.name) }
                    }
                }
            }

            VStack(spacing: 3) {
                if profile.isRunning {
                    sidebarNavRow(
                        title: "Overview",
                        systemImage: "gauge.with.dots.needle.33percent",
                        selection: .overview(profile.name)
                    )

                    sidebarNavRow(
                        title: "Containers",
                        systemImage: "cube.box",
                        selection: .containers(profile.name),
                        badgeCount: runningContainerCount(for: profile.name),
                        badgeIsRunning: true
                    )

                    sidebarNavRow(
                        title: "Images",
                        systemImage: "square.stack.3d.up",
                        selection: .images(profile.name),
                        badgeCount: imageCount(for: profile.name),
                        badgeIsRunning: false
                    )
                } else {
                    sidebarNavRow(
                        title: "Overview",
                        systemImage: "gauge.with.dots.needle.33percent",
                        selection: .overview(profile.name),
                        statusLabel: profile.status.rawValue,
                        isBroken: profile.status == .broken
                    )
                }
            }
        }
        .padding(10)
        .background(
            RoundedRectangle(cornerRadius: 12, style: .continuous)
                .fill(isCurrentProfile ? ColimaTheme.surface.opacity(0.95) : ColimaTheme.surface.opacity(0.55))
        )
        .overlay(
            RoundedRectangle(cornerRadius: 12, style: .continuous)
                .strokeBorder(
                    isCurrentProfile ? ColimaTheme.borderStrong : ColimaTheme.border,
                    lineWidth: 1
                )
        )
    }

    private func hardwareSummary(for profile: ColimaProfile) -> String {
        var parts: [String] = []
        if let cpus = profile.cpus { parts.append("\(cpus)C") }
        if let mem = profile.formattedMemory { parts.append(mem) }
        if let disk = profile.formattedDisk { parts.append(disk) }
        if let arch = profile.arch {
            parts.append(arch == "aarch64" ? "arm64" : arch)
        }
        return parts.joined(separator: " · ")
    }

    private func sidebarNavRow(
        title: String,
        systemImage: String,
        selection: ProfileStore.SidebarSelection,
        badgeCount: Int? = nil,
        badgeIsRunning: Bool = false,
        statusLabel: String? = nil,
        isBroken: Bool = false
    ) -> some View {
        let isSelected = store.sidebarSelection == selection

        return Button {
            store.sidebarSelection = selection
        } label: {
            HStack(spacing: 8) {
                Capsule()
                    .fill(isSelected ? ColimaTheme.accent : Color.clear)
                    .frame(width: 3, height: 16)
                    .shadow(color: isSelected ? ColimaTheme.accent.opacity(0.6) : .clear, radius: 4)
                    .accessibilityHidden(true)

                Image(systemName: systemImage)
                    .font(.system(size: 12.5, weight: isSelected ? .semibold : .regular))
                    .foregroundStyle(isSelected ? ColimaTheme.accent : .secondary)
                    .frame(width: 17)
                    .accessibilityHidden(true)

                Text(title)
                    .font(.subheadline.weight(isSelected ? .semibold : .medium))
                    .foregroundStyle(.primary)

                Spacer()

                if let badgeCount, badgeCount > 0 {
                    Text("\(badgeCount)")
                        .font(.caption2.weight(.semibold).monospacedDigit())
                        .foregroundStyle(badgeIsRunning ? ColimaTheme.runningText : ColimaTheme.stoppedText)
                        .padding(.horizontal, 6)
                        .padding(.vertical, 2)
                        .background(Capsule().fill(badgeIsRunning ? ColimaTheme.runningFill : ColimaTheme.stoppedFill))
                } else if let statusLabel {
                    Text(statusLabel)
                        .font(.caption2.weight(.medium))
                        .foregroundStyle(isBroken ? ColimaTheme.destructive : ColimaTheme.stoppedText)
                        .padding(.horizontal, 7)
                        .padding(.vertical, 2)
                        .background(Capsule().fill(isBroken ? ColimaTheme.destructiveFill : ColimaTheme.stoppedFill))
                }
            }
            .padding(.leading, 4)
            .padding(.trailing, 8)
            .frame(height: 30)
            .background(
                RoundedRectangle(cornerRadius: 8, style: .continuous)
                    .fill(isSelected ? ColimaTheme.sidebarSelectedFill : Color.clear)
            )
            .overlay(
                RoundedRectangle(cornerRadius: 8, style: .continuous)
                    .strokeBorder(isSelected ? ColimaTheme.accent.opacity(0.28) : Color.clear, lineWidth: 1)
            )
            .contentShape(RoundedRectangle(cornerRadius: 8, style: .continuous))
        }
        .buttonStyle(.plain)
        .colimaHoverRow(isSelected: false)
    }

    private var bottomSystemDock: some View {
        VStack(alignment: .leading, spacing: 8) {
            if !store.dockerContexts.isEmpty {
                HStack(spacing: 7) {
                    Image(systemName: "network")
                        .font(.caption.weight(.semibold))
                        .foregroundStyle(ColimaTheme.accent)
                        .accessibilityHidden(true)

                    Text("Context")
                        .font(.caption2.weight(.semibold))
                        .foregroundStyle(.secondary)

                    Spacer(minLength: 4)

                    Picker("Docker context", selection: selectedDockerContext) {
                        ForEach(store.dockerContexts) { context in
                            Text(context.name).tag(context.name)
                        }
                    }
                    .labelsHidden()
                    .controlSize(.small)
                    .frame(maxWidth: 132)
                }
                .padding(.horizontal, 10)
                .padding(.vertical, 6)
                .background(
                    RoundedRectangle(cornerRadius: 9, style: .continuous)
                        .fill(ColimaTheme.surface.opacity(0.75))
                )
                .overlay(
                    RoundedRectangle(cornerRadius: 9, style: .continuous)
                        .strokeBorder(ColimaTheme.border, lineWidth: 1)
                )
            }

            HStack(spacing: 8) {
                VStack(alignment: .leading, spacing: 1) {
                    Text(host.isAppleSilicon ? "Apple Silicon" : "Intel Mac")
                        .font(.caption2.weight(.semibold))
                        .foregroundStyle(.primary)
                    Text("\(host.cpuCount)C · \(host.memoryGB) GB RAM")
                        .font(.caption2.monospacedDigit())
                        .foregroundStyle(.secondary)
                }

                Spacer(minLength: 4)

                appearanceSwitcherPill
            }
            .padding(.horizontal, 10)
            .padding(.vertical, 8)
            .background(
                RoundedRectangle(cornerRadius: 10, style: .continuous)
                    .fill(ColimaTheme.surface.opacity(0.75))
            )
            .overlay(
                RoundedRectangle(cornerRadius: 10, style: .continuous)
                    .strokeBorder(ColimaTheme.border, lineWidth: 1)
            )
        }
    }

    private var appearanceSwitcherPill: some View {
        HStack(spacing: 2) {
            ForEach(ColimaAppearanceMode.allCases) { mode in
                let isSelected = settings.appearanceMode == mode
                Button {
                    settings.appearanceMode = mode
                } label: {
                    Image(systemName: mode.systemImage)
                        .font(.system(size: 11, weight: .semibold))
                        .foregroundStyle(isSelected ? ColimaTheme.accent : .secondary)
                        .frame(width: 24, height: 22)
                        .background(
                            RoundedRectangle(cornerRadius: 6, style: .continuous)
                                .fill(isSelected ? ColimaTheme.surfaceElevated : Color.clear)
                        )
                        .overlay(
                            RoundedRectangle(cornerRadius: 6, style: .continuous)
                                .strokeBorder(isSelected ? ColimaTheme.accent.opacity(0.32) : Color.clear, lineWidth: 1)
                        )
                }
                .buttonStyle(.plain)
                .help("\(mode.rawValue) appearance")
                .accessibilityLabel("\(mode.rawValue) appearance")
            }
        }
        .padding(2)
        .background(
            RoundedRectangle(cornerRadius: 8, style: .continuous)
                .fill(ColimaTheme.surfaceInset)
        )
        .overlay(
            RoundedRectangle(cornerRadius: 8, style: .continuous)
                .strokeBorder(ColimaTheme.border, lineWidth: 1)
        )
    }

    private func runningContainerCount(for profileName: String) -> Int? {
        if containerStore.activeProfileName == profileName {
            return containerStore.runningContainers.count
        }
        return store.runningContainersByProfile[profileName]?.count
    }

    private func imageCount(for profileName: String) -> Int? {
        guard imageStore.activeProfileName == profileName, !imageStore.images.isEmpty else {
            return nil
        }
        return imageStore.images.count
    }

    // MARK: - Detail Content

    @ViewBuilder
    private var detailContent: some View {
        VStack(spacing: 0) {
            if let error = store.lastError {
                ErrorBannerView(message: error) {
                    store.dismissError()
                }
                .padding(.horizontal, 20)
                .padding(.top, 12)
            }

            if store.profiles.isEmpty {
                ColimaEmptyStateView(
                    title: "No profiles yet",
                    message: "Create a Colima profile to launch Linux virtual machines, containers, and local images.",
                    systemImage: "shippingbox"
                ) {
                    Button {
                        store.showNewProfileSheet = true
                    } label: {
                        Label("Create profile", systemImage: "plus")
                    }
                    .buttonStyle(ColimaPrimaryButtonStyle())
                }
            } else if let profile = selectedProfile {
                let effectiveSelection = store.sidebarSelection ?? .overview(profile.name)
                switch effectiveSelection {
                case .overview:
                    ProfileDetailView(profile: profile, store: store)
                case .containers:
                    ContainersView(
                        profile: profile,
                        containerStore: containerStore,
                        profileStore: store,
                        onOpenImages: {
                            store.sidebarSelection = .images(profile.name)
                        }
                    )
                case .images:
                    ImagesView(
                        profile: profile,
                        imageStore: imageStore,
                        containerStore: containerStore,
                        profileStore: store
                    )
                }
            } else {
                ColimaEmptyStateView(
                    title: "Select a profile",
                    message: "Choose a Colima profile from the sidebar to inspect its configuration and workloads.",
                    systemImage: "sidebar.left"
                )
            }
        }
    }

    private func statusDotColor(for status: ProfileStatus) -> Color {
        switch status {
        case .running: ColimaTheme.runningDot
        case .stopped, .unknown: ColimaTheme.stoppedDot
        case .broken: ColimaTheme.destructive
        }
    }

    private func ensureValidSelection() {
        if let selection = store.sidebarSelection,
           store.profiles.contains(where: { $0.name == selection.profileName }) {
            return
        }
        if let first = store.profiles.first {
            store.sidebarSelection = .overview(first.name)
        } else {
            store.sidebarSelection = nil
        }
    }

    private func syncEngineStores() {
        guard let profile = selectedProfile else {
            containerStore.configure(profileName: nil, engine: nil)
            imageStore.configure(profileName: nil, engine: nil)
            return
        }

        let engine: (any ContainerEngine)? = profile.isRunning ? store.engine(for: profile) : nil
        containerStore.configure(profileName: profile.name, engine: engine)
        imageStore.configure(profileName: profile.name, engine: engine)
    }
}
