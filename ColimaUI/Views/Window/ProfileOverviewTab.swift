import SwiftUI

/// Asymmetric Bento overview featuring radial arc telemetry, Quick Launchpad, hardware matrix, sockets, and console preview.
struct ProfileOverviewTab: View {
    let profile: ColimaProfile
    @Bindable var store: ProfileStore

    private let host = HostCapabilities.current

    private var status: ColimaStatus? {
        store.statusByProfile[profile.name]
    }

    private var cpuCores: Int? {
        status?.cpu ?? profile.cpus
    }

    private var cpuValue: String {
        cpuCores.map { "\($0) vCPU" } ?? "—"
    }

    private var cpuFraction: Double? {
        guard let cpuCores, host.cpuCount > 0 else { return nil }
        return Double(cpuCores) / Double(host.cpuCount)
    }

    private var cpuRatioBadge: String? {
        guard let cpuFraction else { return nil }
        return "\(Int((min(1.0, cpuFraction) * 100).rounded()))%"
    }

    private var memoryBytes: Int64? {
        status?.memory ?? profile.memory
    }

    private var memoryValue: String {
        memoryBytes?.formatted(.byteCount(style: .binary)) ?? "—"
    }

    private var memoryFraction: Double? {
        guard let memoryBytes, host.memoryGB > 0 else { return nil }
        let memGB = Double(memoryBytes) / (1024.0 * 1024.0 * 1024.0)
        return memGB / Double(host.memoryGB)
    }

    private var memoryRatioBadge: String? {
        guard let memoryFraction else { return nil }
        return "\(Int((min(1.0, memoryFraction) * 100).rounded()))%"
    }

    private var diskValue: String {
        if let bytes = status?.disk ?? profile.disk {
            return bytes.formatted(.byteCount(style: .binary))
        }
        return "—"
    }

    private var runtimeValue: String {
        (status?.runtime ?? profile.runtime ?? "docker").capitalized
    }

    private var isKubernetesEnabled: Bool {
        (status?.kubernetes ?? profile.kubernetes) == true
    }

    private var friendlyDriverName: String {
        guard let raw = status?.driver, !raw.isEmpty else {
            return host.isAppleSilicon ? "Apple VZ" : "QEMU"
        }
        if raw.localizedCaseInsensitiveContains("virtualization") {
            return "Apple VZ"
        }
        return raw
    }

    private var recentLogLines: [String] {
        Array((store.logsByProfile[profile.name] ?? []).suffix(3))
    }

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                instrumentationRow

                HStack(alignment: .top, spacing: 14) {
                    VStack(alignment: .leading, spacing: 14) {
                        quickLaunchpadCard
                        hardwareMatrixCard
                    }
                    .frame(maxWidth: .infinity)

                    VStack(alignment: .leading, spacing: 14) {
                        socketsAndEndpointsCard
                        consoleActivityCard
                    }
                    .frame(maxWidth: .infinity)
                }
            }
            .padding(20)
        }
        .task(id: "\(profile.id)-\(profile.isRunning)") {
            await store.loadStatus(for: profile.name)
        }
    }

    // MARK: - Row 1: Instrumentation Cluster

    private var instrumentationRow: some View {
        LazyVGrid(
            columns: [
                GridItem(.flexible(), spacing: 12),
                GridItem(.flexible(), spacing: 12),
                GridItem(.flexible(), spacing: 12),
                GridItem(.flexible(), spacing: 12),
            ],
            spacing: 12
        ) {
            ColimaResourceGaugeCard(
                title: "CPU",
                value: cpuValue,
                subtitle: "of \(host.cpuCount) cores",
                ratioBadge: cpuRatioBadge,
                fraction: cpuFraction,
                systemImage: "cpu",
                tint: ColimaTheme.accent,
                secondaryTint: ColimaTheme.accentCyan
            )

            ColimaResourceGaugeCard(
                title: "Memory",
                value: memoryValue,
                subtitle: "of \(host.memoryGB) GB",
                ratioBadge: memoryRatioBadge,
                fraction: memoryFraction,
                systemImage: "memorychip",
                tint: ColimaTheme.memoryTint,
                secondaryTint: ColimaTheme.accent
            )

            ColimaResourceGaugeCard(
                title: "Storage",
                value: diskValue,
                subtitle: status?.mountType.map { "\($0) · Dynamic disk" } ?? "Dynamic virtual disk",
                ratioBadge: status?.mountType,
                fraction: nil,
                systemImage: "internaldrive",
                tint: ColimaTheme.diskTint
            )

            ColimaResourceGaugeCard(
                title: "Engine",
                value: runtimeValue,
                subtitle: isKubernetesEnabled ? "Kubernetes cluster active" : "Container runtime ready",
                ratioBadge: isKubernetesEnabled ? "K8s" : (status?.arch ?? profile.arch),
                fraction: nil,
                systemImage: "shippingbox.fill",
                tint: ColimaTheme.runningDot
            )
        }
    }

    // MARK: - Left Column: Launchpad & Hardware Matrix

    private var quickLaunchpadCard: some View {
        ColimaCard(padding: 15) {
            VStack(alignment: .leading, spacing: 12) {
                ColimaSectionHeader("Quick Launchpad", systemImage: "bolt.fill")

                LazyVGrid(
                    columns: [
                        GridItem(.flexible(), spacing: 10),
                        GridItem(.flexible(), spacing: 10),
                    ],
                    spacing: 10
                ) {
                    ColimaQuickActionTile(
                        title: "Open Shell",
                        subtitle: "Terminal SSH",
                        systemImage: "terminal.fill",
                        tint: ColimaTheme.accent
                    ) {
                        store.openShell(for: profile.name)
                    }
                    .disabled(!profile.isRunning)

                    ColimaQuickActionTile(
                        title: "Containers",
                        subtitle: "Stacks & logs",
                        systemImage: "cube.box.fill",
                        tint: ColimaTheme.runningDot
                    ) {
                        store.sidebarSelection = .containers(profile.name)
                    }
                    .disabled(!profile.isRunning)

                    ColimaQuickActionTile(
                        title: "Images",
                        subtitle: "Layers & pull",
                        systemImage: "square.stack.3d.up.fill",
                        tint: ColimaTheme.memoryTint
                    ) {
                        store.sidebarSelection = .images(profile.name)
                    }
                    .disabled(!profile.isRunning)

                    ColimaQuickActionTile(
                        title: "Config",
                        subtitle: "colima.yaml",
                        systemImage: "doc.text.fill",
                        tint: ColimaTheme.diskTint
                    ) {
                        store.selectedProfileTab = .config
                    }
                }
            }
        }
    }

    private var hardwareMatrixCard: some View {
        ColimaCard(padding: 15) {
            VStack(alignment: .leading, spacing: 12) {
                ColimaSectionHeader("Virtualization & Architecture", systemImage: "cpu.fill")

                LazyVGrid(
                    columns: [
                        GridItem(.flexible(), spacing: 10),
                        GridItem(.flexible(), spacing: 10),
                    ],
                    spacing: 10
                ) {
                    hardwareTile(
                        title: "Hypervisor",
                        value: friendlyDriverName,
                        systemImage: "sparkles.rectangle.stack.fill",
                        tint: ColimaTheme.accent
                    )

                    hardwareTile(
                        title: "Arch",
                        value: status?.arch ?? profile.arch ?? "—",
                        systemImage: "cpu",
                        tint: ColimaTheme.accentCyan
                    )

                    hardwareTile(
                        title: "Filesystem",
                        value: status?.mountType ?? "—",
                        systemImage: "externaldrive.connected.to.line.below.fill",
                        tint: ColimaTheme.diskTint
                    )

                    hardwareTile(
                        title: "Kubernetes",
                        value: isKubernetesEnabled ? "Enabled" : "Disabled",
                        systemImage: "helm",
                        tint: isKubernetesEnabled ? ColimaTheme.runningDot : ColimaTheme.stoppedDot
                    )
                }
            }
        }
    }

    private func hardwareTile(
        title: String,
        value: String,
        systemImage: String,
        tint: Color
    ) -> some View {
        HStack(spacing: 10) {
            ColimaIconBadge(systemName: systemImage, tint: tint, size: 30)

            VStack(alignment: .leading, spacing: 2) {
                Text(title)
                    .font(.caption2.weight(.semibold))
                    .foregroundStyle(.secondary)
                    .textCase(.uppercase)
                    .tracking(0.4)

                Text(value)
                    .font(.subheadline.weight(.semibold))
                    .lineLimit(1)
                    .minimumScaleFactor(0.8)
            }
            Spacer(minLength: 0)
        }
        .padding(10)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(
            RoundedRectangle(cornerRadius: 9, style: .continuous)
                .fill(ColimaTheme.surfaceInset)
        )
        .overlay(
            RoundedRectangle(cornerRadius: 9, style: .continuous)
                .strokeBorder(ColimaTheme.border, lineWidth: 1)
        )
    }

    // MARK: - Right Column: Endpoints & Console Activity

    private var socketsAndEndpointsCard: some View {
        ColimaCard(padding: 15) {
            VStack(alignment: .leading, spacing: 12) {
                ColimaSectionHeader("Sockets & CLI Endpoints", systemImage: "link")

                VStack(spacing: 8) {
                    endpointRow(label: "Docker Context", value: profile.dockerContextName)

                    if let address = status?.address ?? profile.address, !address.isEmpty {
                        endpointRow(label: "VM IP Address", value: address)
                    }

                    if let dockerSocket = status?.dockerSocket, !dockerSocket.isEmpty {
                        endpointRow(label: "Docker Socket", value: dockerSocket)

                        VStack(alignment: .leading, spacing: 5) {
                            Text("Shell export")
                                .font(.caption2.weight(.semibold))
                                .foregroundStyle(.secondary)
                                .textCase(.uppercase)
                                .tracking(0.4)

                            ColimaCommandPreviewBox(
                                command: "export DOCKER_HOST=\"\(dockerSocket)\"",
                                copyAccessibilityLabel: "Copy DOCKER_HOST export command"
                            )
                        }
                        .padding(.top, 2)
                    }

                    if let containerdSocket = status?.containerdSocket, !containerdSocket.isEmpty {
                        endpointRow(label: "Containerd Socket", value: containerdSocket)
                    }
                }
            }
        }
    }

    private func endpointRow(label: String, value: String) -> some View {
        HStack(spacing: 10) {
            VStack(alignment: .leading, spacing: 2) {
                Text(label)
                    .font(.caption2.weight(.semibold))
                    .foregroundStyle(.secondary)
                    .textCase(.uppercase)
                    .tracking(0.4)

                Text(value)
                    .font(.system(.caption, design: .monospaced).weight(.medium))
                    .textSelection(.enabled)
                    .lineLimit(1)
                    .truncationMode(.middle)
            }
            .frame(maxWidth: .infinity, alignment: .leading)

            ColimaCopyButton(
                textToCopy: value,
                accessibilityLabel: "Copy \(label)"
            )
        }
        .padding(.horizontal, 11)
        .padding(.vertical, 8)
        .background(
            RoundedRectangle(cornerRadius: 9, style: .continuous)
                .fill(ColimaTheme.surfaceInset)
        )
        .overlay(
            RoundedRectangle(cornerRadius: 9, style: .continuous)
                .strokeBorder(ColimaTheme.border, lineWidth: 1)
        )
    }

    private var consoleActivityCard: some View {
        ColimaCard(padding: 15) {
            VStack(alignment: .leading, spacing: 10) {
                ColimaSectionHeader("Console Activity", systemImage: "terminal") {
                    Button {
                        store.selectedProfileTab = .logs
                    } label: {
                        HStack(spacing: 4) {
                            Text("Open Console")
                            Image(systemName: "arrow.right")
                                .font(.system(size: 10, weight: .bold))
                        }
                        .font(.caption.weight(.semibold))
                        .foregroundStyle(ColimaTheme.accent)
                    }
                    .buttonStyle(.plain)
                }

                VStack(spacing: 0) {
                    ColimaTerminalHeader(
                        title: "colima · \(profile.name)",
                        isStreaming: store.isInFlight(profile.name)
                    )

                    Divider()
                        .background(ColimaTheme.consoleBorder)

                    VStack(alignment: .leading, spacing: 4) {
                        if recentLogLines.isEmpty {
                            ColimaConsoleLineText(line: "$ colima status -p \(profile.name)")
                            ColimaConsoleLineText(
                                line: "INFO  Profile '\(profile.name)' is \(profile.status.rawValue.lowercased()) (\(runtimeValue), \(cpuValue), \(memoryValue))."
                            )
                        } else {
                            ForEach(Array(recentLogLines.enumerated()), id: \.offset) { _, line in
                                ColimaConsoleLineText(line: line)
                                    .lineLimit(1)
                            }
                        }
                    }
                    .padding(12)
                    .frame(maxWidth: .infinity, alignment: .leading)
                }
                .background(
                    RoundedRectangle(cornerRadius: 10, style: .continuous)
                        .fill(ColimaTheme.consoleBackground)
                )
                .overlay(
                    RoundedRectangle(cornerRadius: 10, style: .continuous)
                        .strokeBorder(ColimaTheme.consoleBorder, lineWidth: 1)
                )
                .clipShape(RoundedRectangle(cornerRadius: 10, style: .continuous))
            }
        }
    }
}
