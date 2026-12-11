import AppKit
import SwiftUI

/// Modal sheet for configuring, presetting, validating, and creating a new Colima profile.
struct NewProfileSheet: View {
    @Bindable var store: ProfileStore

    @Environment(\.dismiss) private var dismiss
    @State private var config = ProfileCreateConfig()
    @State private var hasEditedName = false
    @State private var attemptedSubmit = false

    private let host = HostCapabilities.current

    private struct ProfilePreset: Identifiable {
        let id: String
        let title: String
        let subtitle: String
        let cpu: Int
        let memoryGB: Int
        let diskGB: Int
        let kubernetes: Bool
    }

    private var presets: [ProfilePreset] {
        [
            ProfilePreset(id: "light", title: "Lightweight", subtitle: "2C · 2G", cpu: 2, memoryGB: 2, diskGB: 40, kubernetes: false),
            ProfilePreset(id: "std", title: "Standard", subtitle: "4C · 4G", cpu: min(4, host.cpuCount), memoryGB: min(4, max(2, host.memoryGB - 2)), diskGB: 60, kubernetes: false),
            ProfilePreset(id: "power", title: "Power Dev", subtitle: "6C · 8G", cpu: min(6, host.cpuCount), memoryGB: min(8, max(2, host.memoryGB - 2)), diskGB: 100, kubernetes: false),
            ProfilePreset(id: "k8s", title: "K8s Lab", subtitle: "4C · 8G · K8s", cpu: min(4, host.cpuCount), memoryGB: min(8, max(2, host.memoryGB - 2)), diskGB: 80, kubernetes: true),
        ]
    }

    private var existingNames: Set<String> {
        Set(store.profiles.map(\.name))
    }

    private var allValidationErrors: [ProfileValidationError] {
        config.validate(existingNames: existingNames, host: host)
    }

    private var visibleValidationErrors: [ProfileValidationError] {
        allValidationErrors.filter { error in
            if case .emptyName = error {
                return hasEditedName || attemptedSubmit
            }
            return true
        }
    }

    private var canCreate: Bool {
        allValidationErrors.isEmpty && !store.isInFlight(config.name)
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            header
            Divider()

            ScrollView {
                VStack(alignment: .leading, spacing: 12) {
                    presetsSection
                    identitySection
                    resourcesSection
                    optionsSection
                    validationSection
                }
                .padding(16)
            }
            .background(ColimaTheme.canvasBackground)

            Divider()

            VStack(alignment: .leading, spacing: 6) {
                Text("Command preview")
                    .font(.caption2.weight(.bold))
                    .foregroundStyle(.secondary)
                    .textCase(.uppercase)
                    .tracking(0.5)

                ColimaCommandPreviewBox(
                    command: config.commandPreview(),
                    copyAccessibilityLabel: "Copy command preview"
                )
            }
            .padding(.horizontal, 16)
            .padding(.vertical, 9)
            .background(ColimaTheme.surface)

            Divider()
            footer
        }
        .frame(width: 600, height: 796)
    }

    private var header: some View {
        HStack(spacing: 12) {
            ColimaIconBadge(systemName: "plus.square.on.square", tint: ColimaTheme.accent, size: 38, glow: true)

            VStack(alignment: .leading, spacing: 2) {
                Text("New Colima Profile")
                    .font(.system(.headline, design: .rounded).weight(.bold))
                Text("Select a balanced preset or tailor compute allocations and VM runtime options.")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }

            Spacer()
        }
        .padding(.horizontal, 20)
        .padding(.vertical, 12)
        .background(
            ZStack(alignment: .topLeading) {
                ColimaTheme.surface
                RadialGradient(
                    colors: [ColimaTheme.heroGlowIdle, .clear],
                    center: .topLeading,
                    startRadius: 5,
                    endRadius: 260
                )
            }
        )
    }

    private var presetsSection: some View {
        VStack(alignment: .leading, spacing: 7) {
            Text("Quick presets")
                .font(.caption2.weight(.bold))
                .foregroundStyle(.secondary)
                .textCase(.uppercase)
                .tracking(0.5)

            HStack(spacing: 8) {
                ForEach(presets) { preset in
                    let isSelected = config.cpu == preset.cpu
                        && config.memoryGB == preset.memoryGB
                        && config.diskGB == preset.diskGB
                        && config.kubernetes == preset.kubernetes

                    ColimaPresetChip(
                        title: preset.title,
                        subtitle: preset.subtitle,
                        isSelected: isSelected,
                        fillWidth: true
                    ) {
                        config.cpu = preset.cpu
                        config.memoryGB = preset.memoryGB
                        config.diskGB = preset.diskGB
                        config.kubernetes = preset.kubernetes
                    }
                    .frame(maxWidth: .infinity)
                }
            }
        }
    }

    private var identitySection: some View {
        ColimaCard(padding: 13) {
            VStack(alignment: .leading, spacing: 11) {
                ColimaSectionHeader("Profile Identity", systemImage: "server.rack")

                HStack(alignment: .top, spacing: 12) {
                    VStack(alignment: .leading, spacing: 5) {
                        Text("Profile name")
                            .font(.caption.weight(.semibold))
                            .foregroundStyle(.secondary)

                        ColimaTextField(
                            placeholder: "e.g. dev",
                            text: $config.name,
                            systemImage: "server.rack",
                            monospaced: true
                        )
                        .onChange(of: config.name) { _, newValue in
                            if !newValue.isEmpty {
                                hasEditedName = true
                            }
                        }
                    }
                    .frame(maxWidth: .infinity)

                    VStack(alignment: .leading, spacing: 5) {
                        Text("VM type")
                            .font(.caption.weight(.semibold))
                            .foregroundStyle(.secondary)

                        ColimaSegmentedControl(
                            items: VMType.allCases,
                            selection: $config.vmType,
                            title: { $0 == .vz ? "Apple VZ" : "QEMU" }
                        )
                    }
                    .frame(maxWidth: .infinity)
                }

                HStack(alignment: .top, spacing: 12) {
                    VStack(alignment: .leading, spacing: 5) {
                        Text("Runtime")
                            .font(.caption.weight(.semibold))
                            .foregroundStyle(.secondary)

                        ColimaSegmentedControl(
                            items: ContainerRuntime.allCases,
                            selection: $config.runtime,
                            title: { $0.displayName }
                        )
                    }
                    .frame(maxWidth: .infinity)

                    VStack(alignment: .leading, spacing: 5) {
                        Text("Architecture")
                            .font(.caption.weight(.semibold))
                            .foregroundStyle(.secondary)

                        ColimaSegmentedControl(
                            items: VMArchitecture.allCases,
                            selection: $config.arch,
                            title: { $0.rawValue }
                        )
                    }
                    .frame(maxWidth: .infinity)
                }
            }
        }
    }

    private var resourcesSection: some View {
        ColimaCard(padding: 13) {
            VStack(alignment: .leading, spacing: 10) {
                ColimaSectionHeader("Compute Allocation", systemImage: "cpu") {
                    ColimaMetaChip(text: "Host: \(host.cpuCount) CPUs · \(host.memoryGB) GB RAM", monospaced: true)
                }

                HStack(spacing: 10) {
                    ColimaStepperField(
                        title: "CPU cores",
                        unit: "vCPU",
                        value: $config.cpu,
                        range: 1...max(1, host.cpuCount * 2),
                        step: 1,
                        allocationFraction: Double(config.cpu) / Double(max(1, host.cpuCount)),
                        tint: ColimaTheme.accent
                    )

                    ColimaStepperField(
                        title: "Memory",
                        unit: "GB",
                        value: $config.memoryGB,
                        range: 1...max(2, host.memoryGB),
                        step: 1,
                        allocationFraction: Double(config.memoryGB) / Double(max(1, host.memoryGB)),
                        tint: ColimaTheme.memoryTint
                    )

                    ColimaStepperField(
                        title: "Disk",
                        unit: "GB",
                        value: $config.diskGB,
                        range: 5...2048,
                        step: 5,
                        allocationFraction: nil,
                        tint: ColimaTheme.diskTint
                    )
                }
            }
        }
    }

    private var optionsSection: some View {
        ColimaCard(padding: 13) {
            VStack(alignment: .leading, spacing: 7) {
                ColimaSectionHeader("Features", systemImage: "sparkles")

                featureToggleRow(
                    title: "Enable Kubernetes",
                    flag: "--kubernetes",
                    isOn: $config.kubernetes
                )

                Divider()

                featureToggleRow(
                    title: "Enable Rosetta x86_64 emulation",
                    flag: "--vz-rosetta",
                    isOn: $config.rosetta
                )

                Divider()

                featureToggleRow(
                    title: "Assign reachable IP address",
                    flag: "--network-address",
                    isOn: $config.networkAddress
                )
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        }
    }

    private func featureToggleRow(title: String, flag: String, isOn: Binding<Bool>) -> some View {
        HStack(spacing: 8) {
            Text(title)
                .font(.subheadline)

            ColimaMetaChip(text: flag, monospaced: true)

            Spacer()

            Toggle(title, isOn: isOn)
                .labelsHidden()
                .toggleStyle(.switch)
                .controlSize(.small)
                .tint(ColimaTheme.accent)
        }
    }

    @ViewBuilder
    private var validationSection: some View {
        if !visibleValidationErrors.isEmpty {
            VStack(alignment: .leading, spacing: 6) {
                ForEach(Array(visibleValidationErrors.enumerated()), id: \.offset) { _, error in
                    HStack(alignment: .top, spacing: 8) {
                        Image(systemName: "exclamationmark.circle.fill")
                            .foregroundStyle(ColimaTheme.destructive)
                            .accessibilityHidden(true)
                        Text(error.localizedDescription)
                            .font(.caption)
                            .foregroundStyle(ColimaTheme.destructive)
                    }
                }
            }
            .padding(12)
            .frame(maxWidth: .infinity, alignment: .leading)
            .background(
                RoundedRectangle(cornerRadius: 8, style: .continuous)
                    .fill(ColimaTheme.destructiveFill)
            )
            .overlay(
                RoundedRectangle(cornerRadius: 8, style: .continuous)
                    .strokeBorder(ColimaTheme.destructive.opacity(0.28), lineWidth: 1)
            )
        }
    }

    private var footer: some View {
        HStack(spacing: 10) {
            Spacer()

            Button("Cancel") {
                dismiss()
            }
            .buttonStyle(ColimaSecondaryButtonStyle())
            .keyboardShortcut(.cancelAction)

            Button("Create & Start") {
                attemptedSubmit = true
                guard canCreate else { return }
                let pendingConfig = config
                store.sidebarSelection = .overview(pendingConfig.name)
                store.selectedProfileTab = .logs
                dismiss()
                Task {
                    await store.createAndStart(config: pendingConfig)
                }
            }
            .buttonStyle(ColimaPrimaryButtonStyle())
            .disabled(!canCreate)
        }
        .padding(.horizontal, 20)
        .padding(.vertical, 12)
        .background(ColimaTheme.surface)
    }
}
