import AppKit
import SwiftUI

/// Menu bar card showing a Colima profile's status, zero-clipping 3-pill hardware spec row, actions, and running containers.
struct ProfilePopoverCard: View {
    let profile: ColimaProfile
    @Bindable var store: ProfileStore

    @Environment(\.openURL) private var openURL
    @Environment(\.openWindow) private var openWindow

    private var isInFlight: Bool {
        store.isInFlight(profile.name)
    }

    private var runningContainers: [Container] {
        store.runningContainersByProfile[profile.name] ?? []
    }

    private var status: ColimaStatus? {
        store.statusByProfile[profile.name]
    }

    private var specChips: [(icon: String, text: String, tint: Color?)] {
        var chips: [(String, String, Color?)] = []
        let runtime = status?.runtime ?? profile.runtime
        let rawArch = status?.arch ?? profile.arch
        let shortArch = rawArch == "aarch64" ? "arm64" : rawArch

        if let runtime, !runtime.isEmpty, let shortArch, !shortArch.isEmpty {
            chips.append(("shippingbox", "\(runtime) · \(shortArch)", nil))
        } else if let runtime, !runtime.isEmpty {
            chips.append(("shippingbox", runtime, nil))
        } else if let shortArch, !shortArch.isEmpty {
            chips.append(("cpu.fill", shortArch, nil))
        }

        let cpus = status?.cpu ?? profile.cpus
        let mem = (status?.memory ?? profile.memory)?.formatted(.byteCount(style: .binary))
        if let cpus, let mem {
            chips.append(("cpu", "\(cpus)C · \(mem)", nil))
        } else if let cpus {
            chips.append(("cpu", "\(cpus)C", nil))
        } else if let mem {
            chips.append(("memorychip", mem, nil))
        }

        if let disk = (status?.disk ?? profile.disk)?.formatted(.byteCount(style: .binary)) {
            chips.append(("internaldrive", disk, nil))
        }

        if (status?.kubernetes ?? profile.kubernetes) == true {
            chips.append(("helm", "K8s", ColimaTheme.accent))
        }

        return chips.isEmpty ? [("network", profile.dockerContextName, nil)] : chips
    }

    var body: some View {
        ColimaCard(
            padding: 0,
            interactiveHover: true,
            glowTint: profile.isRunning ? ColimaTheme.runningDot : nil
        ) {
            VStack(alignment: .leading, spacing: 0) {
                if profile.isRunning {
                    Rectangle()
                        .fill(
                            LinearGradient(
                                colors: [ColimaTheme.runningDot, ColimaTheme.accent],
                                startPoint: .leading,
                                endPoint: .trailing
                            )
                        )
                        .frame(height: 3)
                        .accessibilityHidden(true)
                }

                VStack(alignment: .leading, spacing: 10) {
                    HStack(alignment: .center, spacing: 8) {
                        Text(profile.name)
                            .font(.system(.subheadline, design: .rounded).weight(.bold))
                            .lineLimit(1)

                        ProfileStatusBadge(status: profile.status)

                        Spacer(minLength: 4)

                        if isInFlight {
                            ProgressView()
                                .controlSize(.small)
                                .frame(width: 28, height: 28)
                        }

                        if profile.isRunning {
                            ColimaIconButton(
                                systemName: "arrow.triangle.2.circlepath",
                                size: 28,
                                accessibilityLabel: "Restart \(profile.name)"
                            ) {
                                Task { await store.restart(profile: profile.name) }
                            }
                            .disabled(isInFlight)

                            Button("Stop") {
                                Task { await store.stop(profile: profile.name) }
                            }
                            .buttonStyle(ColimaDestructiveButtonStyle(compact: true))
                            .disabled(isInFlight)
                        } else {
                            Button("Start") {
                                Task { await store.start(profile: profile.name) }
                            }
                            .buttonStyle(ColimaPrimaryButtonStyle(compact: true))
                            .disabled(isInFlight)
                        }
                    }

                    HStack(spacing: 5) {
                        ForEach(specChips, id: \.text) { chip in
                            ColimaMetaChip(
                                text: chip.text,
                                systemImage: chip.icon,
                                monospaced: false,
                                tint: chip.tint
                            )
                        }
                    }

                    if profile.isRunning {
                        VStack(alignment: .leading, spacing: 6) {
                            HStack(spacing: 6) {
                                Text("Containers")
                                    .font(.caption2.weight(.bold))
                                    .foregroundStyle(.secondary)
                                    .textCase(.uppercase)
                                    .tracking(0.4)

                                Text("\(runningContainers.count) running")
                                    .font(.caption2.weight(.semibold).monospacedDigit())
                                    .foregroundStyle(.secondary)
                                    .padding(.horizontal, 6)
                                    .padding(.vertical, 1)
                                    .background(Capsule().fill(ColimaTheme.surfaceInset))

                                Spacer()

                                Button {
                                    store.sidebarSelection = .containers(profile.name)
                                    openWindow(id: "main")
                                    NSApp.activate(ignoringOtherApps: true)
                                } label: {
                                    HStack(spacing: 3) {
                                        Text("Show all")
                                        Image(systemName: "chevron.right")
                                            .font(.system(size: 9, weight: .semibold))
                                    }
                                    .font(.caption.weight(.semibold))
                                    .foregroundStyle(ColimaTheme.accent)
                                }
                                .buttonStyle(.plain)
                            }

                            if runningContainers.isEmpty {
                                Text("No running containers")
                                    .font(.caption)
                                    .foregroundStyle(.tertiary)
                                    .padding(.vertical, 4)
                            } else {
                                VStack(spacing: 0) {
                                    ForEach(Array(runningContainers.prefix(5).enumerated()), id: \.element.id) { index, container in
                                        containerRow(container)
                                        if index < min(5, runningContainers.count) - 1 {
                                            Divider()
                                        }
                                    }
                                }
                                .background(
                                    RoundedRectangle(cornerRadius: 8, style: .continuous)
                                        .fill(ColimaTheme.surfaceInset)
                                )
                                .overlay(
                                    RoundedRectangle(cornerRadius: 8, style: .continuous)
                                        .strokeBorder(ColimaTheme.border, lineWidth: 1)
                                )
                                .clipShape(RoundedRectangle(cornerRadius: 8, style: .continuous))
                            }
                        }
                        .padding(.top, 2)
                    }
                }
                .padding(12)
            }
            .clipShape(RoundedRectangle(cornerRadius: ColimaMetrics.cardRadius, style: .continuous))
        }
    }

    private func containerRow(_ container: Container) -> some View {
        let isStopping = store.isPopoverContainerInFlight(container.id, in: profile.name)
        return HStack(spacing: 8) {
            Circle()
                .fill(ColimaTheme.runningDot)
                .frame(width: 7, height: 7)
                .accessibilityHidden(true)

            VStack(alignment: .leading, spacing: 3) {
                Text(container.displayName)
                    .font(.caption.weight(.semibold))
                    .lineLimit(1)

                if !container.publishedPorts.isEmpty {
                    HStack(spacing: 4) {
                        ForEach(container.publishedPorts.prefix(3)) { port in
                            if let url = port.browserURL {
                                Button {
                                    openURL(url)
                                } label: {
                                    HStack(spacing: 2) {
                                        Text(port.label)
                                        Image(systemName: "arrow.up.right")
                                            .font(.system(size: 8, weight: .bold))
                                    }
                                    .font(.system(.caption2, design: .monospaced))
                                    .padding(.horizontal, 5)
                                    .padding(.vertical, 2)
                                    .background(
                                        RoundedRectangle(cornerRadius: 4, style: .continuous)
                                            .fill(ColimaTheme.accent.opacity(0.14))
                                    )
                                    .foregroundStyle(ColimaTheme.accent)
                                }
                                .buttonStyle(.plain)
                                .accessibilityLabel("Open port \(port.hostPort) in browser")
                            }
                        }
                    }
                }
            }

            Spacer(minLength: 4)

            if isStopping {
                ProgressView()
                    .controlSize(.small)
                    .frame(width: 26, height: 26)
            } else {
                ColimaIconButton(
                    systemName: "stop.circle",
                    size: 26,
                    tint: ColimaTheme.destructive,
                    filled: false,
                    accessibilityLabel: "Stop \(container.displayName)"
                ) {
                    Task {
                        await store.stopPopoverContainer(container.id, in: profile.name)
                    }
                }
            }
        }
        .padding(.horizontal, 9)
        .padding(.vertical, 6)
        .colimaHoverRow()
    }
}
