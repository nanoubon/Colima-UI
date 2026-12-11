import SwiftUI

/// Container orchestration workspace with hero telemetry header, separated Compose stack cards, and docked inspector.
struct ContainersView: View {
    let profile: ColimaProfile
    @Bindable var containerStore: ContainerStore
    @Bindable var profileStore: ProfileStore
    let onOpenImages: () -> Void

    @Environment(\.openURL) private var openURL
    @State private var inspectorTab: ContainerInspectorTab = .logs
    @State private var collapsedGroupIDs: Set<String> = []
    @State private var pendingAction: PendingContainerDestructiveAction?
    @State private var showPruneNotice = true

    private var inspectedContainer: Container? {
        guard let id = containerStore.inspectedContainerID else { return nil }
        return containerStore.containers.first(where: { $0.id == id })
    }

    private var isCompactLayout: Bool {
        inspectedContainer != nil
    }

    private var hasSelectedRunningContainers: Bool {
        containerStore.containers.contains { container in
            containerStore.selectedIDs.contains(container.id) && (container.isRunning || container.isPaused)
        }
    }

    private var totalCPUUsage: Double {
        containerStore.runningContainers.reduce(0.0) { sum, container in
            sum + (containerStore.statsByID[container.id]?.cpuPercent ?? 0.0)
        }
    }

    private var totalMemoryUsageBytes: Int64 {
        containerStore.runningContainers.reduce(0) { sum, container in
            sum + (containerStore.statsByID[container.id]?.memUsageBytes ?? 0)
        }
    }

    var body: some View {
        Group {
            if !profile.isRunning {
                stoppedProfileView
            } else {
                runningWorkspaceView
            }
        }
        .sheet(item: $pendingAction) { action in
            ConfirmDestructiveSheet(
                confirmation: action.confirmation,
                onConfirm: {
                    Task { await action.perform() }
                },
                onCancel: {
                    pendingAction = nil
                }
            )
        }
        .onAppear {
            updatePolling()
        }
        .onDisappear {
            containerStore.stopPolling()
            containerStore.stopLogStream()
        }
        .onChange(of: profile.id) { _, _ in
            collapsedGroupIDs = []
            updatePolling()
        }
        .onChange(of: profile.isRunning) { _, _ in
            updatePolling()
        }
        .onChange(of: containerStore.lastPruneNotice) { _, newValue in
            showPruneNotice = newValue != nil
        }
    }

    // MARK: - Stopped State

    private var stoppedProfileView: some View {
        ColimaEmptyStateView(
            title: "Start profile to manage containers",
            message: "Profile '\(profile.name)' is currently \(profile.status.rawValue.lowercased()).",
            systemImage: "cube.box"
        ) {
            if profileStore.isInFlight(profile.name) {
                ProgressView("Starting \(profile.name)…")
                    .controlSize(.small)
            } else {
                Button {
                    Task { await profileStore.start(profile: profile.name) }
                } label: {
                    Label("Start VM", systemImage: "play.fill")
                }
                .buttonStyle(ColimaPrimaryButtonStyle())
            }
        }
    }

    // MARK: - Running Workspace

    private var runningWorkspaceView: some View {
        VStack(spacing: 0) {
            workspaceHeader
            Divider()

            HSplitView {
                mainListPane
                    .frame(minWidth: 500, maxWidth: .infinity, maxHeight: .infinity)

                if let container = inspectedContainer {
                    ContainerInspectorView(
                        container: container,
                        containerStore: containerStore,
                        selectedTab: $inspectorTab,
                        onClose: {
                            Task { await containerStore.selectForInspection(nil) }
                        }
                    )
                    .frame(minWidth: 340, idealWidth: 390, maxWidth: 480, maxHeight: .infinity)
                }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
        }
    }

    private var workspaceHeader: some View {
        let running = containerStore.runningContainers.count
        let inactive = max(0, containerStore.containers.count - running)
        let stacks = containerStore.groupedContainers.count(where: \.isComposeProject)

        return ColimaWorkspaceHeader(
            title: "Containers",
            systemImage: "cube.box.fill",
            tint: ColimaTheme.runningDot,
            glowColor: ColimaTheme.heroGlowRunning,
            badges: {
                ColimaMetaChip(
                    text: profile.name,
                    systemImage: "server.rack",
                    monospaced: true,
                    tint: ColimaTheme.accent
                )
            },
            actions: {
                HStack(spacing: 8) {
                    if !containerStore.selectedIDs.isEmpty {
                        let count = containerStore.selectedIDs.count
                        Button {
                            Task { await containerStore.stopSelected() }
                        } label: {
                            Label("Stop (\(count))", systemImage: "stop.fill")
                        }
                        .buttonStyle(ColimaSecondaryButtonStyle(compact: true))
                        .disabled(!hasSelectedRunningContainers)

                        Button {
                            confirmBulkRemove(ids: Array(containerStore.selectedIDs))
                        } label: {
                            Label("Remove (\(count))", systemImage: "trash")
                        }
                        .buttonStyle(ColimaDestructiveButtonStyle(compact: true, prominent: true))
                    }

                    Button {
                        confirmPruneContainers()
                    } label: {
                        Label("Prune", systemImage: "trash.slash")
                    }
                    .buttonStyle(ColimaSecondaryButtonStyle(compact: true))

                    ColimaIconButton(
                        systemName: "arrow.clockwise",
                        size: 28,
                        accessibilityLabel: "Refresh containers"
                    ) {
                        Task {
                            await containerStore.refresh()
                            await containerStore.refreshStats()
                        }
                    }
                }
            },
            bottomBar: {
                if !containerStore.containers.isEmpty {
                    ScrollView(.horizontal, showsIndicators: false) {
                        HStack(spacing: 8) {
                            kpiPill(
                                icon: "play.circle.fill",
                                tint: ColimaTheme.runningDot,
                                label: "Running",
                                value: "\(running)"
                            )

                            kpiPill(
                                icon: "pause.circle.fill",
                                tint: ColimaTheme.stoppedDot,
                                label: "Stopped",
                                value: "\(inactive)"
                            )

                            if stacks > 0 {
                                kpiPill(
                                    icon: "square.stack.3d.down.right.fill",
                                    tint: ColimaTheme.accent,
                                    label: "Stacks",
                                    value: "\(stacks)"
                                )
                            }

                            if running > 0 {
                                kpiPill(
                                    icon: "cpu",
                                    tint: ColimaTheme.accentCyan,
                                    label: "CPU",
                                    value: String(format: "%.1f%%", totalCPUUsage)
                                )

                                if totalMemoryUsageBytes > 0 {
                                    kpiPill(
                                        icon: "memorychip",
                                        tint: ColimaTheme.memoryTint,
                                        label: "Mem",
                                        value: totalMemoryUsageBytes.formatted(.byteCount(style: .binary))
                                    )
                                }
                            }
                        }
                    }
                }
            }
        )
    }

    private var mainListPane: some View {
        VStack(spacing: 0) {
            filterToolbar
            Divider()

            if let error = containerStore.lastError {
                ErrorBannerView(message: error) {
                    containerStore.dismissError()
                }
                .padding(.horizontal, 16)
                .padding(.top, 12)
            }

            if showPruneNotice, let notice = containerStore.lastPruneNotice {
                ColimaNoticeBanner(
                    kind: .success,
                    message: notice,
                    onDismiss: { showPruneNotice = false },
                    dismissAccessibilityLabel: "Dismiss notice"
                )
                .padding(.horizontal, 16)
                .padding(.top, 12)
            }

            if containerStore.containers.isEmpty {
                if containerStore.isLoading && !containerStore.hasLoadedOnce {
                    ProgressView("Loading containers…")
                        .frame(maxWidth: .infinity, maxHeight: .infinity)
                } else {
                    emptyContainersView
                }
            } else if containerStore.groupedContainers.isEmpty {
                emptyFilterView
            } else {
                containerStackCards
            }
        }
    }

    private var filterToolbar: some View {
        let allVisible = containerStore.filteredContainers.map(\.id)
        let allSelected = !allVisible.isEmpty && allVisible.allSatisfy { containerStore.selectedIDs.contains($0) }

        return HStack(spacing: 10) {
            ColimaSearchField(
                placeholder: "Filter containers…",
                text: $containerStore.searchText,
                clearAccessibilityLabel: "Clear container search"
            )
            .frame(minWidth: 150, maxWidth: 230)

            filterPillControl

            Spacer(minLength: 4)

            if !containerStore.containers.isEmpty {
                HStack(spacing: 6) {
                    ColimaCheckbox(
                        isChecked: allSelected,
                        accessibilityLabel: "Select all visible containers"
                    ) {
                        toggleSelectAll()
                    }

                    Button(allSelected ? "Deselect all" : "Select all") {
                        toggleSelectAll()
                    }
                    .buttonStyle(.plain)
                    .font(.caption.weight(.medium))
                    .foregroundStyle(.secondary)
                    .fixedSize(horizontal: true, vertical: false)
                }
            }
        }
        .padding(.horizontal, 16)
        .padding(.vertical, 9)
        .background(ColimaTheme.surface.opacity(0.65))
    }

    private func kpiPill(icon: String, tint: Color, label: String, value: String) -> some View {
        HStack(spacing: 6) {
            Image(systemName: icon)
                .font(.caption2.weight(.semibold))
                .foregroundStyle(tint)
                .accessibilityHidden(true)

            Text(label)
                .font(.caption2.weight(.medium))
                .foregroundStyle(.secondary)
                .lineLimit(1)

            Text(value)
                .font(.caption.weight(.bold).monospacedDigit())
                .foregroundStyle(.primary)
                .lineLimit(1)
        }
        .fixedSize(horizontal: true, vertical: false)
        .padding(.horizontal, 9)
        .padding(.vertical, 5)
        .background(
            RoundedRectangle(cornerRadius: 7, style: .continuous)
                .fill(ColimaTheme.surfaceInset)
        )
        .overlay(
            RoundedRectangle(cornerRadius: 7, style: .continuous)
                .strokeBorder(ColimaTheme.border, lineWidth: 1)
        )
    }

    private var filterPillControl: some View {
        let total = containerStore.containers.count
        let running = containerStore.runningContainers.count
        let stopped = max(0, total - running)

        return HStack(spacing: 2) {
            ForEach(ContainerFilter.allCases) { option in
                let isSelected = containerStore.filter == option
                let count: Int = {
                    switch option {
                    case .all: total
                    case .running: running
                    case .stopped: stopped
                    }
                }()

                Button {
                    containerStore.filter = option
                } label: {
                    HStack(spacing: 4) {
                        Text(option.rawValue)
                        if total > 0 {
                            Text("\(count)")
                                .font(.caption2.weight(.semibold).monospacedDigit())
                                .foregroundStyle(isSelected ? ColimaTheme.accent : .secondary)
                        }
                    }
                    .font(.caption.weight(isSelected ? .semibold : .medium))
                    .foregroundStyle(isSelected ? Color.primary : Color.secondary)
                    .fixedSize(horizontal: true, vertical: false)
                    .padding(.horizontal, 10)
                    .frame(height: 24)
                    .background(
                        RoundedRectangle(cornerRadius: 6, style: .continuous)
                            .fill(isSelected ? ColimaTheme.surfaceElevated : Color.clear)
                    )
                    .overlay(
                        RoundedRectangle(cornerRadius: 6, style: .continuous)
                            .strokeBorder(isSelected ? ColimaTheme.borderStrong : Color.clear, lineWidth: 1)
                    )
                }
                .buttonStyle(.plain)
            }
        }
        .padding(3)
        .background(
            RoundedRectangle(cornerRadius: 8, style: .continuous)
                .fill(ColimaTheme.surfaceInset)
        )
        .overlay(
            RoundedRectangle(cornerRadius: 8, style: .continuous)
                .strokeBorder(ColimaTheme.border, lineWidth: 1)
        )
    }

    private var emptyContainersView: some View {
        ColimaEmptyStateView(
            title: "No containers yet",
            message: "Pull an image and launch a container to monitor logs, CPU/memory metrics, and ports.",
            systemImage: "cube.box"
        ) {
            Button {
                onOpenImages()
            } label: {
                Label("Pull image", systemImage: "arrow.down.circle")
            }
            .buttonStyle(ColimaPrimaryButtonStyle())
        }
    }

    private var emptyFilterView: some View {
        ColimaEmptyStateView(
            title: "No matching containers",
            message: "Try adjusting your search query or status filter.",
            systemImage: "line.3.horizontal.decrease.circle",
            tint: ColimaTheme.stoppedDot
        ) {
            Button("Clear filters") {
                containerStore.searchText = ""
                containerStore.filter = .all
            }
            .buttonStyle(ColimaSecondaryButtonStyle())
        }
    }

    // MARK: - Separated Compose Stack Cards

    private var containerStackCards: some View {
        ScrollView {
            LazyVStack(alignment: .leading, spacing: 12) {
                ForEach(containerStore.groupedContainers) { group in
                    ColimaCard(
                        padding: 0,
                        glowTint: group.isComposeProject ? ColimaTheme.accent : nil
                    ) {
                        VStack(alignment: .leading, spacing: 0) {
                            groupHeaderRow(group)

                            if !collapsedGroupIDs.contains(group.id) {
                                Divider()
                                columnHeaderRow
                                Divider()

                                ForEach(Array(group.containers.enumerated()), id: \.element.id) { index, container in
                                    containerRow(container)
                                    if index < group.containers.count - 1 {
                                        Divider()
                                    }
                                }
                            }
                        }
                        .clipShape(RoundedRectangle(cornerRadius: ColimaMetrics.cardRadius, style: .continuous))
                    }
                }
            }
            .padding(16)
        }
    }

    private var columnHeaderRow: some View {
        HStack(spacing: 8) {
            Color.clear.frame(width: 24, height: 14)
            Text("State").frame(width: 86, alignment: .leading)
            Text(isCompactLayout ? "Container" : "Name").frame(minWidth: 110, maxWidth: .infinity, alignment: .leading)

            if !isCompactLayout {
                Text("Image").frame(minWidth: 130, maxWidth: .infinity, alignment: .leading)
                Text("Status").frame(width: 108, alignment: .leading)
            }

            Text("Ports").frame(width: isCompactLayout ? 96 : 116, alignment: .leading)

            if !isCompactLayout {
                Text("CPU %").frame(width: 58, alignment: .trailing)
                Text("Memory").frame(width: 92, alignment: .trailing)
            }

            Text("Actions").frame(width: 96, alignment: .trailing)
        }
        .font(.caption2.weight(.bold))
        .foregroundStyle(.secondary)
        .textCase(.uppercase)
        .tracking(0.5)
        .padding(.horizontal, 12)
        .padding(.vertical, 6)
        .background(ColimaTheme.surfaceInset.opacity(0.5))
    }

    private func groupHeaderRow(_ group: ContainerGroup) -> some View {
        let isCollapsed = collapsedGroupIDs.contains(group.id)
        let runningCount = group.containers.count(where: \.isRunning)
        let anyInFlight = group.containers.contains { containerStore.isInFlight($0.id) }
        let canStartAny = group.containers.contains { !$0.isRunning }
        let canStopAny = group.containers.contains { $0.isRunning || $0.isPaused }

        return HStack(spacing: 8) {
            Button {
                if isCollapsed {
                    collapsedGroupIDs.remove(group.id)
                } else {
                    collapsedGroupIDs.insert(group.id)
                }
            } label: {
                Image(systemName: isCollapsed ? "chevron.right" : "chevron.down")
                    .font(.caption.weight(.semibold))
                    .foregroundStyle(.secondary)
                    .frame(width: 24, height: 24)
            }
            .buttonStyle(.plain)
            .accessibilityLabel(isCollapsed ? "Expand \(group.title)" : "Collapse \(group.title)")

            ColimaIconBadge(
                systemName: group.isComposeProject ? "square.stack.3d.down.right.fill" : "cube.box",
                tint: group.isComposeProject ? ColimaTheme.accent : ColimaTheme.stoppedDot,
                size: 26
            )

            Text(group.title)
                .font(.subheadline.weight(.semibold))
                .lineLimit(1)

            Text("\(runningCount)/\(group.containers.count) running")
                .font(.caption2.weight(.semibold).monospacedDigit())
                .foregroundStyle(runningCount > 0 ? ColimaTheme.runningText : ColimaTheme.stoppedText)
                .padding(.horizontal, 8)
                .padding(.vertical, 2)
                .background(Capsule().fill(runningCount > 0 ? ColimaTheme.runningFill : ColimaTheme.stoppedFill))

            Spacer(minLength: 4)

            if isCompactLayout {
                ColimaIconButton(
                    systemName: "play.fill",
                    size: 26,
                    accessibilityLabel: "Start all in \(group.title)"
                ) {
                    Task { await containerStore.startGroup(group) }
                }
                .disabled(anyInFlight || !canStartAny)

                ColimaIconButton(
                    systemName: "stop.fill",
                    size: 26,
                    accessibilityLabel: "Stop all in \(group.title)"
                ) {
                    Task { await containerStore.stopGroup(group) }
                }
                .disabled(anyInFlight || !canStopAny)

                ColimaIconButton(
                    systemName: "trash",
                    size: 26,
                    filled: true,
                    isDestructive: true,
                    accessibilityLabel: "Remove all in \(group.title)"
                ) {
                    confirmRemoveGroup(group)
                }
                .disabled(anyInFlight)
            } else {
                Button {
                    Task { await containerStore.startGroup(group) }
                } label: {
                    Label("Start all", systemImage: "play.fill")
                }
                .buttonStyle(ColimaSecondaryButtonStyle(compact: true))
                .disabled(anyInFlight || !canStartAny)

                Button {
                    Task { await containerStore.stopGroup(group) }
                } label: {
                    Label("Stop all", systemImage: "stop.fill")
                }
                .buttonStyle(ColimaSecondaryButtonStyle(compact: true))
                .disabled(anyInFlight || !canStopAny)

                Button {
                    confirmRemoveGroup(group)
                } label: {
                    Label("Remove all", systemImage: "trash")
                }
                .buttonStyle(ColimaDestructiveButtonStyle(compact: true))
                .disabled(anyInFlight)
            }
        }
        .padding(.horizontal, 12)
        .padding(.vertical, 9)
        .background(
            group.isComposeProject
                ? ColimaTheme.accent.opacity(0.06)
                : ColimaTheme.surfaceInset.opacity(0.75)
        )
    }

    private func containerRow(_ container: Container) -> some View {
        let isSelected = containerStore.selectedIDs.contains(container.id)
        let isInspected = containerStore.inspectedContainerID == container.id
        let isInFlight = containerStore.isInFlight(container.id)
        let stats = containerStore.statsByID[container.id]

        return HStack(spacing: 8) {
            ColimaCheckbox(
                isChecked: isSelected,
                accessibilityLabel: "Select \(container.displayName)"
            ) {
                if isSelected {
                    containerStore.selectedIDs.remove(container.id)
                } else {
                    containerStore.selectedIDs.insert(container.id)
                }
            }

            ContainerStateBadge(state: container.state)
                .frame(width: 86, alignment: .leading)

            VStack(alignment: .leading, spacing: 2) {
                Text(container.displayName)
                    .font(.body.weight(.semibold))
                    .lineLimit(1)
                if isCompactLayout {
                    Text("\(String(container.id.prefix(12))) · \(container.image)")
                        .font(.system(.caption2, design: .monospaced))
                        .foregroundStyle(.secondary)
                        .lineLimit(1)
                        .truncationMode(.middle)
                } else {
                    Text(String(container.id.prefix(12)))
                        .font(.system(.caption2, design: .monospaced))
                        .foregroundStyle(.secondary)
                }
            }
            .frame(minWidth: 110, maxWidth: .infinity, alignment: .leading)

            if !isCompactLayout {
                HStack {
                    ColimaMetaChip(text: container.image, monospaced: true)
                }
                .help(container.image)
                .frame(minWidth: 130, maxWidth: .infinity, alignment: .leading)

                Text(container.status.isEmpty ? container.state.rawValue.capitalized : container.status)
                    .font(.caption)
                    .foregroundStyle(.secondary)
                    .lineLimit(1)
                    .frame(width: 108, alignment: .leading)
            }

            portsCell(for: container)
                .frame(width: isCompactLayout ? 96 : 116, alignment: .leading)

            if !isCompactLayout {
                Text(container.isRunning ? stats.map { String(format: "%.1f%%", $0.cpuPercent) } ?? "—" : "—")
                    .font(.system(.caption, design: .monospaced).monospacedDigit())
                    .frame(width: 58, alignment: .trailing)

                Text(container.isRunning ? stats.map { $0.memUsageRaw.isEmpty ? "—" : $0.memUsageRaw } ?? "—" : "—")
                    .font(.system(.caption, design: .monospaced).monospacedDigit())
                    .lineLimit(1)
                    .frame(width: 92, alignment: .trailing)
            }

            rowActionsCell(for: container, isInFlight: isInFlight)
                .frame(width: 96, alignment: .trailing)
        }
        .padding(.horizontal, 12)
        .padding(.vertical, 9)
        .colimaHoverRow(isSelected: isInspected)
        .contentShape(Rectangle())
        .onTapGesture {
            Task { await containerStore.selectForInspection(container.id) }
        }
    }

    @ViewBuilder
    private func portsCell(for container: Container) -> some View {
        if container.publishedPorts.isEmpty {
            Text("—")
                .font(.caption)
                .foregroundStyle(.tertiary)
        } else {
            ScrollView(.horizontal, showsIndicators: false) {
                HStack(spacing: 4) {
                    ForEach(container.publishedPorts) { port in
                        Button {
                            if let url = port.browserURL {
                                openURL(url)
                            }
                        } label: {
                            HStack(spacing: 2) {
                                Text(port.label)
                                Image(systemName: "arrow.up.right")
                                    .font(.system(size: 8, weight: .bold))
                            }
                            .font(.system(.caption2, design: .monospaced).weight(.medium))
                            .padding(.horizontal, 7)
                            .padding(.vertical, 3)
                            .background(
                                Capsule().fill(
                                    container.isRunning
                                        ? ColimaTheme.accent.opacity(0.15)
                                        : ColimaTheme.surfaceInset
                                )
                            )
                            .overlay(
                                Capsule().strokeBorder(
                                    container.isRunning
                                        ? ColimaTheme.accent.opacity(0.28)
                                        : ColimaTheme.border,
                                    lineWidth: 1
                                )
                            )
                            .foregroundStyle(container.isRunning ? ColimaTheme.accent : .secondary)
                        }
                        .buttonStyle(.plain)
                        .disabled(!container.isRunning || port.browserURL == nil)
                        .accessibilityLabel("Open port \(port.hostPort) in browser")
                    }
                }
            }
        }
    }

    private func rowActionsCell(for container: Container, isInFlight: Bool) -> some View {
        HStack(spacing: 4) {
            if isInFlight {
                ProgressView()
                    .controlSize(.small)
                    .frame(width: 26, height: 26)
            } else if container.isRunning {
                ColimaIconButton(
                    systemName: "stop.fill",
                    size: 26,
                    tint: ColimaTheme.destructive,
                    filled: false,
                    accessibilityLabel: "Stop \(container.displayName)"
                ) {
                    Task { await containerStore.stop(container.id) }
                }
            } else if container.isPaused {
                ColimaIconButton(
                    systemName: "play.fill",
                    size: 26,
                    tint: ColimaTheme.accent,
                    filled: false,
                    accessibilityLabel: "Unpause \(container.displayName)"
                ) {
                    Task { await containerStore.unpause(container.id) }
                }
            } else {
                ColimaIconButton(
                    systemName: "play.fill",
                    size: 26,
                    tint: ColimaTheme.accent,
                    filled: false,
                    accessibilityLabel: "Start \(container.displayName)"
                ) {
                    Task { await containerStore.start(container.id) }
                }
            }

            ColimaIconButton(
                systemName: "arrow.clockwise",
                size: 26,
                filled: false,
                accessibilityLabel: "Restart \(container.displayName)"
            ) {
                Task { await containerStore.restart(container.id) }
            }
            .disabled(isInFlight || (!container.isRunning && !container.isPaused))

            Menu {
                if container.isRunning {
                    Button {
                        Task { await containerStore.pause(container.id) }
                    } label: {
                        Label("Pause", systemImage: "pause.fill")
                    }
                } else if container.isPaused {
                    Button {
                        Task { await containerStore.unpause(container.id) }
                    } label: {
                        Label("Unpause", systemImage: "play.fill")
                    }
                }

                Button {
                    containerStore.openShell(for: container.id)
                } label: {
                    Label("Shell", systemImage: "terminal")
                }
                .disabled(!container.isRunning)

                Button {
                    inspectorTab = .logs
                    Task {
                        await containerStore.selectForInspection(container.id)
                        containerStore.startLogStream(for: container.id)
                    }
                } label: {
                    Label("Logs", systemImage: "text.alignleft")
                }

                Button {
                    inspectorTab = .inspect
                    Task { await containerStore.selectForInspection(container.id) }
                } label: {
                    Label("Inspect", systemImage: "info.circle")
                }

                Button {
                    inspectorTab = .stats
                    Task { await containerStore.selectForInspection(container.id) }
                } label: {
                    Label("Stats", systemImage: "chart.xyaxis.line")
                }

                Divider()

                Button(role: .destructive) {
                    confirmKill(container)
                } label: {
                    Label("Kill", systemImage: "bolt.slash")
                }
                .disabled(!container.isRunning && !container.isPaused)

                Button(role: .destructive) {
                    confirmRemove(container)
                } label: {
                    Label("Remove", systemImage: "trash")
                }
            } label: {
                Image(systemName: "ellipsis.circle")
                    .font(.system(size: 13, weight: .medium))
                    .foregroundStyle(.secondary)
                    .frame(width: 26, height: 26)
            }
            .menuStyle(.borderlessButton)
            .frame(width: 26, height: 26)
            .disabled(isInFlight)
            .accessibilityLabel("More actions for \(container.displayName)")
        }
    }

    // MARK: - Helpers & Confirmations

    private func updatePolling() {
        if profile.isRunning {
            containerStore.startPolling()
        } else {
            containerStore.stopPolling()
        }
    }

    private func toggleSelectAll() {
        let visibleIDs = Set(containerStore.filteredContainers.map(\.id))
        guard !visibleIDs.isEmpty else { return }
        if visibleIDs.isSubset(of: containerStore.selectedIDs) {
            containerStore.selectedIDs.subtract(visibleIDs)
        } else {
            containerStore.selectedIDs.formUnion(visibleIDs)
        }
    }

    private func confirmKill(_ container: Container) {
        pendingAction = PendingContainerDestructiveAction(
            confirmation: .standard(
                title: "Kill \(container.displayName)?",
                message: "This sends SIGKILL to stop '\(container.displayName)' immediately without graceful shutdown.",
                confirmLabel: "Kill"
            ),
            perform: {
                await containerStore.kill(container.id)
            }
        )
    }

    private func confirmRemove(_ container: Container) {
        let shouldForce = container.isRunning || container.isPaused
        pendingAction = PendingContainerDestructiveAction(
            confirmation: .standard(
                title: "Remove \(container.displayName)?",
                message: shouldForce
                    ? "Container '\(container.displayName)' is active and will be force-removed (rm -f). Any unpersisted container state will be lost."
                    : "Container '\(container.displayName)' and its writable layer will be permanently removed.",
                confirmLabel: "Remove"
            ),
            perform: {
                await containerStore.remove(container.id, force: shouldForce)
            }
        )
    }

    private func confirmRemoveGroup(_ group: ContainerGroup) {
        let count = group.containers.count
        let confirmation: DestructiveConfirmation
        if count > 5 {
            confirmation = .strong(
                title: "Remove \(count) containers in \(group.title)?",
                message: "All \(count) containers in '\(group.title)' will be removed (running containers will be force-removed). Type the profile name to confirm.",
                requiredText: profile.name,
                confirmLabel: "Remove \(count)"
            )
        } else {
            confirmation = .standard(
                title: "Remove \(count) container(s) in \(group.title)?",
                message: "All containers in '\(group.title)' will be permanently removed (running containers will be force-removed).",
                confirmLabel: "Remove all"
            )
        }
        pendingAction = PendingContainerDestructiveAction(
            confirmation: confirmation,
            perform: {
                await containerStore.removeGroup(group)
            }
        )
    }

    private func confirmBulkRemove(ids: [String]) {
        let count = ids.count
        let confirmation: DestructiveConfirmation
        if count > 5 {
            confirmation = .strong(
                title: "Remove \(count) selected containers?",
                message: "Removing more than 5 containers requires typing the profile name '\(profile.name)'. Running containers will be force-removed.",
                requiredText: profile.name,
                confirmLabel: "Remove \(count)"
            )
        } else {
            confirmation = .standard(
                title: "Remove \(count) selected container(s)?",
                message: "Selected containers will be permanently removed (running containers will be force-removed).",
                confirmLabel: "Remove \(count)"
            )
        }
        pendingAction = PendingContainerDestructiveAction(
            confirmation: confirmation,
            perform: {
                await containerStore.removeSelected()
            }
        )
    }

    private func confirmPruneContainers() {
        pendingAction = PendingContainerDestructiveAction(
            confirmation: .standard(
                title: "Prune stopped containers?",
                message: "This removes all stopped containers on profile '\(profile.name)'. Running containers and volumes are untouched.",
                confirmLabel: "Prune"
            ),
            perform: {
                await containerStore.pruneContainers()
            }
        )
    }
}

private struct PendingContainerDestructiveAction: Identifiable {
    let confirmation: DestructiveConfirmation
    let perform: @MainActor () async -> Void

    var id: UUID { confirmation.id }
}
