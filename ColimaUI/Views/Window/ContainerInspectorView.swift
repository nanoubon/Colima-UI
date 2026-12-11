import AppKit
import Charts
import SwiftUI

/// Tabs available in the container right-hand inspector panel.
enum ContainerInspectorTab: String, CaseIterable, Identifiable, Sendable, ColimaTabItem {
    case logs = "Logs"
    case stats = "Stats"
    case inspect = "Inspect"
    case exec = "Exec"

    var id: String { rawValue }
    var title: String { rawValue }

    var systemImage: String {
        switch self {
        case .logs: "text.alignleft"
        case .stats: "chart.xyaxis.line"
        case .inspect: "info.circle"
        case .exec: "terminal"
        }
    }
}

/// Docked inspector panel showing line-numbered obsidian logs, Swift Charts telemetry, copyable inspect data, and shell exec.
struct ContainerInspectorView: View {
    let container: Container
    @Bindable var containerStore: ContainerStore
    @Binding var selectedTab: ContainerInspectorTab
    let onClose: () -> Void

    @State private var logSearchText = ""
    @State private var revealedEnvIDs: Set<String> = []

    private var filteredLogLines: [String] {
        let query = logSearchText.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !query.isEmpty else { return containerStore.logLines }
        return containerStore.logLines.filter { $0.localizedCaseInsensitiveContains(query) }
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            inspectorHeader
            Divider()
            tabBar
            Divider()
            tabContent
                .background(ColimaTheme.canvasBackground)
        }
        .frame(minWidth: 340)
        .background(ColimaTheme.surface)
        .onAppear {
            syncLogStream()
        }
        .onDisappear {
            containerStore.stopLogStream()
        }
        .onChange(of: container.id) { _, _ in
            revealedEnvIDs = []
            syncLogStream()
        }
        .onChange(of: selectedTab) { _, _ in
            syncLogStream()
        }
    }

    // MARK: - Header & Tabs

    private var inspectorHeader: some View {
        HStack(spacing: 10) {
            ColimaIconBadge(
                systemName: "cube.fill",
                tint: container.isRunning ? ColimaTheme.runningDot : ColimaTheme.stoppedDot,
                size: 34,
                glow: container.isRunning
            )

            VStack(alignment: .leading, spacing: 3) {
                HStack(spacing: 8) {
                    Text(container.displayName)
                        .font(.system(.headline, design: .rounded).weight(.bold))
                        .lineLimit(1)
                    ContainerStateBadge(state: container.state)
                }

                Text(container.image)
                    .font(.system(.caption, design: .monospaced))
                    .foregroundStyle(.secondary)
                    .lineLimit(1)
                    .truncationMode(.middle)
            }

            Spacer(minLength: 4)

            ColimaIconButton(
                systemName: "terminal",
                size: 28,
                tint: ColimaTheme.accent,
                accessibilityLabel: "Open shell in \(container.displayName)"
            ) {
                containerStore.openShell(for: container.id)
            }
            .disabled(!container.isRunning)

            ColimaIconButton(
                systemName: "xmark",
                size: 28,
                tint: .secondary,
                accessibilityLabel: "Close inspector",
                action: onClose
            )
        }
        .padding(.horizontal, 14)
        .padding(.vertical, 10)
        .background(
            ZStack(alignment: .topLeading) {
                ColimaTheme.surface
                if container.isRunning {
                    RadialGradient(
                        colors: [ColimaTheme.heroGlowRunning.opacity(0.65), .clear],
                        center: .topLeading,
                        startRadius: 5,
                        endRadius: 200
                    )
                }
            }
        )
    }

    private var tabBar: some View {
        ScrollView(.horizontal, showsIndicators: false) {
            ColimaTabBar(
                tabs: ContainerInspectorTab.allCases,
                selection: $selectedTab,
                liveIndicatorTab: containerStore.isStreamingLogs ? .logs : nil
            )
            .padding(.horizontal, 14)
            .padding(.vertical, 8)
        }
        .background(ColimaTheme.surface)
    }

    @ViewBuilder
    private var tabContent: some View {
        switch selectedTab {
        case .logs:
            logsTab
        case .stats:
            statsTab
        case .inspect:
            inspectTab
        case .exec:
            execTab
        }
    }

    // MARK: - Logs Tab

    private var logsTab: some View {
        VStack(alignment: .leading, spacing: 10) {
            HStack(spacing: 8) {
                ColimaSearchField(
                    placeholder: "Filter logs…",
                    text: $logSearchText,
                    clearAccessibilityLabel: "Clear log filter"
                )

                HStack(spacing: 6) {
                    ColimaCheckbox(
                        isChecked: containerStore.followLogs,
                        accessibilityLabel: "Follow log stream"
                    ) {
                        containerStore.followLogs.toggle()
                    }
                    Text("Follow")
                        .font(.caption.weight(.medium))
                        .foregroundStyle(.secondary)
                }
            }

            VStack(spacing: 0) {
                ColimaTerminalHeader(
                    title: "\(container.displayName) · stdout/stderr",
                    isStreaming: containerStore.isStreamingLogs
                ) {
                    ColimaCopyButton(
                        textToCopy: filteredLogLines.joined(separator: "\n"),
                        accessibilityLabel: "Copy logs",
                        onDarkSurface: true
                    )
                    .disabled(filteredLogLines.isEmpty)

                    ColimaIconButton(
                        systemName: "trash",
                        size: 26,
                        onDarkSurface: true,
                        accessibilityLabel: "Clear logs"
                    ) {
                        containerStore.clearLogs()
                    }
                    .disabled(containerStore.logLines.isEmpty)
                }

                Divider()
                    .background(ColimaTheme.consoleBorder)

                ScrollViewReader { proxy in
                    ScrollView {
                        if filteredLogLines.isEmpty {
                            Text(containerStore.logLines.isEmpty
                                 ? "Waiting for container log output…"
                                 : "No log lines match '\(logSearchText)'.")
                                .font(.system(.callout, design: .monospaced))
                                .foregroundStyle(Color.white.opacity(0.55))
                                .frame(maxWidth: .infinity, alignment: .leading)
                                .padding(14)
                        } else {
                            LazyVStack(alignment: .leading, spacing: 4) {
                                ForEach(Array(filteredLogLines.enumerated()), id: \.offset) { index, line in
                                    HStack(alignment: .firstTextBaseline, spacing: 8) {
                                        Text("\(index + 1)")
                                            .font(.system(size: 10, weight: .regular, design: .monospaced).monospacedDigit())
                                            .foregroundStyle(Color.white.opacity(0.28))
                                            .frame(width: 22, alignment: .trailing)
                                            .accessibilityHidden(true)

                                        ColimaConsoleLineText(line: line)
                                    }
                                    .id(index)
                                }
                            }
                            .padding(14)
                        }
                    }
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
                    .onChange(of: filteredLogLines.count) { _, newCount in
                        if containerStore.followLogs && newCount > 0 {
                            proxy.scrollTo(newCount - 1, anchor: .bottom)
                        }
                    }
                }
            }
            .background(
                RoundedRectangle(cornerRadius: 11, style: .continuous)
                    .fill(ColimaTheme.consoleBackground)
            )
            .overlay(
                RoundedRectangle(cornerRadius: 11, style: .continuous)
                    .strokeBorder(ColimaTheme.consoleBorder, lineWidth: 1)
            )
            .clipShape(RoundedRectangle(cornerRadius: 11, style: .continuous))
        }
        .padding(14)
    }

    // MARK: - Stats Tab

    private var statsTab: some View {
        let history = containerStore.statsHistory[container.id] ?? []
        let latest = containerStore.statsByID[container.id] ?? history.last

        return ScrollView {
            VStack(alignment: .leading, spacing: 14) {
                if !container.isRunning {
                    ColimaEmptyStateView(
                        title: "Container is stopped",
                        message: "Start the container to stream real-time CPU, memory, and I/O telemetry.",
                        systemImage: "chart.xyaxis.line",
                        tint: ColimaTheme.stoppedDot
                    )
                    .frame(minHeight: 240)
                } else if history.isEmpty && latest == nil {
                    VStack(spacing: 10) {
                        ProgressView()
                        Text("Collecting container stats…")
                            .font(.subheadline)
                            .foregroundStyle(.secondary)
                    }
                    .frame(maxWidth: .infinity, minHeight: 220)
                } else {
                    if let latest {
                        LazyVGrid(columns: [GridItem(.flexible()), GridItem(.flexible())], spacing: 10) {
                            ColimaStatCard(
                                title: "CPU",
                                value: String(format: "%.2f%%", latest.cpuPercent),
                                systemImage: "cpu",
                                tint: ColimaTheme.accent
                            )
                            ColimaStatCard(
                                title: "Memory",
                                value: latest.memUsageRaw.isEmpty
                                    ? String(format: "%.1f%%", latest.memPercent)
                                    : latest.memUsageRaw,
                                subtitle: String(format: "%.1f%% of limit", latest.memPercent),
                                systemImage: "memorychip",
                                tint: ColimaTheme.memoryTint
                            )
                            ColimaStatCard(
                                title: "Net I/O",
                                value: latest.netIO.isEmpty ? "—" : latest.netIO,
                                systemImage: "network",
                                tint: ColimaTheme.diskTint
                            )
                            ColimaStatCard(
                                title: "Block I/O",
                                value: latest.blockIO.isEmpty ? "—" : latest.blockIO,
                                systemImage: "internaldrive",
                                tint: ColimaTheme.runningDot
                            )
                        }
                    }

                    cpuSparklineCard(samples: history)
                    memorySparklineCard(samples: history)
                }
            }
            .padding(14)
        }
    }

    private func cpuSparklineCard(samples: [ContainerStats]) -> some View {
        let points = Array(samples.suffix(ContainerStore.maxStatsHistorySamples).enumerated())
        let maxCPU = max(10.0, points.map(\.element.cpuPercent).max() ?? 10.0)

        return ColimaCard(padding: 14) {
            VStack(alignment: .leading, spacing: 10) {
                HStack {
                    Text("CPU Utilization")
                        .font(.subheadline.weight(.semibold))
                    Spacer()
                    if let last = points.last?.element {
                        Text(String(format: "%.2f%%", last.cpuPercent))
                            .font(.system(.caption, design: .monospaced).weight(.semibold))
                            .foregroundStyle(ColimaTheme.accent)
                            .padding(.horizontal, 7)
                            .padding(.vertical, 2)
                            .background(Capsule().fill(ColimaTheme.accent.opacity(0.14)))
                    }
                }

                Chart(points, id: \.offset) { index, sample in
                    AreaMark(
                        x: .value("Sample", index),
                        y: .value("CPU %", sample.cpuPercent)
                    )
                    .foregroundStyle(
                        LinearGradient(
                            colors: [ColimaTheme.accent.opacity(0.32), ColimaTheme.accent.opacity(0.02)],
                            startPoint: .top,
                            endPoint: .bottom
                        )
                    )
                    .interpolationMethod(.catmullRom)

                    LineMark(
                        x: .value("Sample", index),
                        y: .value("CPU %", sample.cpuPercent)
                    )
                    .foregroundStyle(ColimaTheme.accent)
                    .lineStyle(StrokeStyle(lineWidth: 2.2, lineCap: .round))
                    .interpolationMethod(.catmullRom)
                }
                .chartYScale(domain: 0...maxCPU)
                .chartXAxis(.hidden)
                .chartYAxis {
                    AxisMarks(position: .leading, values: .automatic(desiredCount: 3)) {
                        AxisGridLine(stroke: StrokeStyle(lineWidth: 0.5, dash: [3, 3]))
                        AxisValueLabel()
                            .font(.caption2.monospacedDigit())
                    }
                }
                .frame(height: 116)
            }
        }
    }

    private func memorySparklineCard(samples: [ContainerStats]) -> some View {
        let points = Array(samples.suffix(ContainerStore.maxStatsHistorySamples).enumerated())
        let maxMB = max(16.0, points.map { Double($0.element.memUsageBytes) / (1024.0 * 1024.0) }.max() ?? 16.0)

        return ColimaCard(padding: 14) {
            VStack(alignment: .leading, spacing: 10) {
                HStack {
                    Text("Memory Footprint (MiB)")
                        .font(.subheadline.weight(.semibold))
                    Spacer()
                    if let last = points.last?.element {
                        Text(last.memUsageRaw.isEmpty ? "—" : last.memUsageRaw)
                            .font(.system(.caption, design: .monospaced).weight(.semibold))
                            .foregroundStyle(ColimaTheme.memoryTint)
                            .padding(.horizontal, 7)
                            .padding(.vertical, 2)
                            .background(Capsule().fill(ColimaTheme.memoryTint.opacity(0.14)))
                    }
                }

                Chart(points, id: \.offset) { index, sample in
                    let megabytes = Double(sample.memUsageBytes) / (1024.0 * 1024.0)
                    AreaMark(
                        x: .value("Sample", index),
                        y: .value("Memory MiB", megabytes)
                    )
                    .foregroundStyle(
                        LinearGradient(
                            colors: [ColimaTheme.memoryTint.opacity(0.32), ColimaTheme.memoryTint.opacity(0.02)],
                            startPoint: .top,
                            endPoint: .bottom
                        )
                    )
                    .interpolationMethod(.catmullRom)

                    LineMark(
                        x: .value("Sample", index),
                        y: .value("Memory MiB", megabytes)
                    )
                    .foregroundStyle(ColimaTheme.memoryTint)
                    .lineStyle(StrokeStyle(lineWidth: 2.2, lineCap: .round))
                    .interpolationMethod(.catmullRom)
                }
                .chartYScale(domain: 0...maxMB)
                .chartXAxis(.hidden)
                .chartYAxis {
                    AxisMarks(position: .leading, values: .automatic(desiredCount: 3)) {
                        AxisGridLine(stroke: StrokeStyle(lineWidth: 0.5, dash: [3, 3]))
                        AxisValueLabel()
                            .font(.caption2.monospacedDigit())
                    }
                }
                .frame(height: 116)
            }
        }
    }

    // MARK: - Inspect Tab

    private var inspectTab: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                ColimaSectionHeader("Container Details", systemImage: "info.circle") {
                    Button {
                        Task { await containerStore.loadInspect(for: container.id) }
                    } label: {
                        Label("Reload", systemImage: "arrow.clockwise")
                    }
                    .buttonStyle(ColimaSecondaryButtonStyle(compact: true))
                }

                if let info = containerStore.inspectInfo, info.id == container.id || info.id.hasPrefix(container.id) {
                    inspectEnvSection(info.env)
                    inspectMountsSection(info.mounts)
                    inspectPortsSection(info.ports)
                    inspectNetworksSection(info.networks)
                } else {
                    VStack(spacing: 10) {
                        ProgressView()
                        Text("Loading inspect metadata…")
                            .font(.subheadline)
                            .foregroundStyle(.secondary)
                    }
                    .frame(maxWidth: .infinity, minHeight: 160)
                    .task(id: container.id) {
                        await containerStore.loadInspect(for: container.id)
                    }
                }
            }
            .padding(14)
        }
    }

    private func inspectEnvSection(_ envVars: [ContainerEnvVar]) -> some View {
        VStack(alignment: .leading, spacing: 8) {
            Text("Environment Variables (\(envVars.count))")
                .font(.caption.weight(.semibold))
                .foregroundStyle(.secondary)
                .textCase(.uppercase)
                .tracking(0.3)

            if envVars.isEmpty {
                emptyInspectHint("No environment variables configured.")
            } else {
                ColimaCard(padding: 0) {
                    VStack(spacing: 0) {
                        ForEach(envVars) { env in
                            let isRevealed = !env.isSecret || revealedEnvIDs.contains(env.id)
                            HStack(spacing: 8) {
                                HStack(spacing: 4) {
                                    if env.isSecret {
                                        Image(systemName: "lock.fill")
                                            .font(.caption2)
                                            .foregroundStyle(ColimaTheme.warningText)
                                            .accessibilityHidden(true)
                                    }
                                    Text(env.key)
                                        .font(.system(.caption, design: .monospaced).weight(.medium))
                                        .textSelection(.enabled)
                                }
                                .frame(minWidth: 105, alignment: .leading)

                                Text(isRevealed ? env.value : "••••••••")
                                    .font(.system(.caption, design: .monospaced))
                                    .foregroundStyle(isRevealed ? .primary : .secondary)
                                    .lineLimit(2)
                                    .textSelection(.enabled)
                                    .frame(maxWidth: .infinity, alignment: .leading)

                                if env.isSecret {
                                    ColimaIconButton(
                                        systemName: isRevealed ? "eye.slash" : "eye",
                                        size: 26,
                                        tint: .secondary,
                                        filled: false,
                                        accessibilityLabel: isRevealed ? "Hide \(env.key)" : "Reveal \(env.key)"
                                    ) {
                                        if revealedEnvIDs.contains(env.id) {
                                            revealedEnvIDs.remove(env.id)
                                        } else {
                                            revealedEnvIDs.insert(env.id)
                                        }
                                    }
                                }
                            }
                            .padding(.horizontal, 12)
                            .padding(.vertical, 7)

                            if env.id != envVars.last?.id {
                                Divider()
                            }
                        }
                    }
                }
            }
        }
    }

    private func inspectMountsSection(_ mounts: [ContainerMount]) -> some View {
        VStack(alignment: .leading, spacing: 8) {
            Text("Mounts (\(mounts.count))")
                .font(.caption.weight(.semibold))
                .foregroundStyle(.secondary)
                .textCase(.uppercase)
                .tracking(0.3)

            if mounts.isEmpty {
                emptyInspectHint("No mounts attached.")
            } else {
                VStack(alignment: .leading, spacing: 8) {
                    ForEach(mounts) { mount in
                        ColimaCard(padding: 12) {
                            VStack(alignment: .leading, spacing: 6) {
                                HStack(spacing: 6) {
                                    ColimaMetaChip(text: mount.type.isEmpty ? "mount" : mount.type)

                                    Text(mount.readOnly ? "RO" : "RW")
                                        .font(.caption2.weight(.semibold))
                                        .foregroundStyle(mount.readOnly ? ColimaTheme.stoppedText : ColimaTheme.accent)
                                        .padding(.horizontal, 7)
                                        .padding(.vertical, 2)
                                        .background(
                                            Capsule().fill(
                                                mount.readOnly
                                                    ? ColimaTheme.stoppedFill
                                                    : ColimaTheme.accent.opacity(0.14)
                                            )
                                        )
                                    Spacer()
                                    ColimaCopyButton(
                                        textToCopy: "\(mount.source):\(mount.destination)",
                                        accessibilityLabel: "Copy mount mapping"
                                    )
                                }
                                Text("\(mount.source) → \(mount.destination)")
                                    .font(.system(.caption, design: .monospaced))
                                    .textSelection(.enabled)
                            }
                            .frame(maxWidth: .infinity, alignment: .leading)
                        }
                    }
                }
            }
        }
    }

    private func inspectPortsSection(_ ports: [String]) -> some View {
        VStack(alignment: .leading, spacing: 8) {
            Text("Ports (\(ports.count))")
                .font(.caption.weight(.semibold))
                .foregroundStyle(.secondary)
                .textCase(.uppercase)
                .tracking(0.3)

            if ports.isEmpty {
                emptyInspectHint("No port bindings configured.")
            } else {
                ColimaCard(padding: 10) {
                    VStack(alignment: .leading, spacing: 6) {
                        ForEach(Array(ports.enumerated()), id: \.offset) { index, port in
                            HStack {
                                Text(port)
                                    .font(.system(.caption, design: .monospaced))
                                    .textSelection(.enabled)
                                    .frame(maxWidth: .infinity, alignment: .leading)
                                ColimaCopyButton(
                                    textToCopy: port,
                                    accessibilityLabel: "Copy port binding"
                                )
                            }
                            if index < ports.count - 1 {
                                Divider()
                            }
                        }
                    }
                }
            }
        }
    }

    private func inspectNetworksSection(_ networks: [ContainerNetwork]) -> some View {
        VStack(alignment: .leading, spacing: 8) {
            Text("Networks (\(networks.count))")
                .font(.caption.weight(.semibold))
                .foregroundStyle(.secondary)
                .textCase(.uppercase)
                .tracking(0.3)

            if networks.isEmpty {
                emptyInspectHint("No networks attached.")
            } else {
                VStack(alignment: .leading, spacing: 8) {
                    ForEach(networks) { network in
                        ColimaCard(padding: 12) {
                            HStack {
                                VStack(alignment: .leading, spacing: 4) {
                                    Text(network.name)
                                        .font(.caption.weight(.semibold))
                                    Text("IP: \(network.ipAddress.isEmpty ? "—" : network.ipAddress) · Gateway: \(network.gateway.isEmpty ? "—" : network.gateway)")
                                        .font(.system(.caption, design: .monospaced))
                                        .foregroundStyle(.secondary)
                                        .textSelection(.enabled)
                                }
                                Spacer()
                                if !network.ipAddress.isEmpty {
                                    ColimaCopyButton(
                                        textToCopy: network.ipAddress,
                                        accessibilityLabel: "Copy \(network.name) IP address"
                                    )
                                }
                            }
                            .frame(maxWidth: .infinity, alignment: .leading)
                        }
                    }
                }
            }
        }
    }

    private func emptyInspectHint(_ text: String) -> some View {
        ColimaCard(padding: 12) {
            Text(text)
                .font(.caption)
                .foregroundStyle(.secondary)
                .frame(maxWidth: .infinity, alignment: .leading)
        }
    }

    // MARK: - Exec Tab

    private var execTab: some View {
        VStack(alignment: .leading, spacing: 14) {
            ColimaCard(padding: 16, glowTint: ColimaTheme.accent) {
                VStack(alignment: .leading, spacing: 14) {
                    HStack(spacing: 12) {
                        ColimaIconBadge(systemName: "terminal.fill", tint: ColimaTheme.accent, size: 38, glow: true)
                        VStack(alignment: .leading, spacing: 2) {
                            Text("Interactive Shell")
                                .font(.headline)
                            Text("Launches Terminal.app inside '\(container.displayName)' using bash with automatic fallback to sh.")
                                .font(.caption)
                                .foregroundStyle(.secondary)
                        }
                    }

                    Button {
                        containerStore.openShell(for: container.id)
                    } label: {
                        Label("Open shell in Terminal", systemImage: "terminal.fill")
                    }
                    .buttonStyle(ColimaPrimaryButtonStyle())
                    .disabled(!container.isRunning)

                    if !container.isRunning {
                        Text("Start the container before opening an interactive shell.")
                            .font(.caption)
                            .foregroundStyle(.secondary)
                    }
                }
                .frame(maxWidth: .infinity, alignment: .leading)
            }

            Spacer()
        }
        .padding(14)
    }

    // MARK: - Helpers

    private func syncLogStream() {
        if selectedTab == .logs {
            containerStore.startLogStream(for: container.id)
        } else {
            containerStore.stopLogStream()
        }
    }
}

/// Adaptive Light/Dark status badge with both semantic color dot and text label.
struct ContainerStateBadge: View {
    let state: ContainerState

    var body: some View {
        HStack(spacing: 5) {
            Circle()
                .fill(dotColor)
                .frame(width: 7, height: 7)
                .accessibilityHidden(true)
            Text(stateLabel)
                .font(.caption2.weight(.semibold))
                .foregroundStyle(textColor)
        }
        .fixedSize(horizontal: true, vertical: false)
        .padding(.horizontal, 8)
        .padding(.vertical, 3)
        .background(Capsule().fill(fillColor))
        .overlay(Capsule().strokeBorder(dotColor.opacity(0.26), lineWidth: 1))
    }

    private var stateLabel: String {
        state.rawValue.capitalized
    }

    private var dotColor: Color {
        switch state {
        case .running: ColimaTheme.runningDot
        case .paused, .restarting: ColimaTheme.warningDot
        case .removing, .dead: ColimaTheme.destructive
        case .exited, .created, .unknown: ColimaTheme.stoppedDot
        }
    }

    private var textColor: Color {
        switch state {
        case .running: ColimaTheme.runningText
        case .paused, .restarting: ColimaTheme.warningText
        case .removing, .dead: ColimaTheme.destructive
        case .exited, .created, .unknown: ColimaTheme.stoppedText
        }
    }

    private var fillColor: Color {
        switch state {
        case .running: ColimaTheme.runningFill
        case .paused, .restarting: ColimaTheme.warningFill
        case .removing, .dead: ColimaTheme.destructiveFill
        case .exited, .created, .unknown: ColimaTheme.stoppedFill
        }
    }
}
