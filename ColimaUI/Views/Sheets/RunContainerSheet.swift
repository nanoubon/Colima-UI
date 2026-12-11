import AppKit
import SwiftUI

/// Modal sheet for configuring and running a container from an image with pinned live CLI preview.
struct RunContainerSheet: View {
    let initialImage: String
    let contextName: String?
    @Bindable var imageStore: ImageStore
    @Bindable var containerStore: ContainerStore

    @Environment(\.dismiss) private var dismiss
    @State private var config: RunContainerConfig
    @State private var isSubmitting = false

    init(
        initialImage: String,
        contextName: String?,
        imageStore: ImageStore,
        containerStore: ContainerStore
    ) {
        self.initialImage = initialImage
        self.contextName = contextName
        self.imageStore = imageStore
        self.containerStore = containerStore
        self._config = State(initialValue: RunContainerConfig(image: initialImage))
    }

    private var validationErrors: [String] {
        config.validate()
    }

    private var previewString: String {
        config.commandPreview(context: contextName)
    }

    private var canRun: Bool {
        validationErrors.isEmpty && !isSubmitting
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            header
            Divider()

            ScrollView {
                VStack(alignment: .leading, spacing: 14) {
                    if let error = imageStore.lastError {
                        ErrorBannerView(message: error) {
                            imageStore.dismissError()
                        }
                    }

                    containerSection
                    portsSection
                    envSection
                    volumesSection
                    runtimeOptionsSection
                    validationSection
                }
                .padding(18)
            }
            .background(ColimaTheme.canvasBackground)

            Divider()

            VStack(alignment: .leading, spacing: 7) {
                Text("Command preview")
                    .font(.caption2.weight(.bold))
                    .foregroundStyle(.secondary)
                    .textCase(.uppercase)
                    .tracking(0.5)

                ColimaCommandPreviewBox(
                    command: previewString,
                    copyAccessibilityLabel: "Copy command preview"
                )
            }
            .padding(.horizontal, 18)
            .padding(.vertical, 12)
            .background(ColimaTheme.surface)

            Divider()
            footer
        }
        .frame(width: 620, height: 740)
    }

    // MARK: - Sections

    private var header: some View {
        HStack(spacing: 12) {
            ColimaIconBadge(systemName: "play.square.stack.fill", tint: ColimaTheme.accent, size: 38, glow: true)

            VStack(alignment: .leading, spacing: 2) {
                Text("Run Container")
                    .font(.system(.headline, design: .rounded).weight(.bold))
                Text("Configure ports, environment variables, and volumes before starting.")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }

            Spacer()
        }
        .padding(.horizontal, 20)
        .padding(.vertical, 14)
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

    private var containerSection: some View {
        ColimaCard(padding: 14) {
            VStack(alignment: .leading, spacing: 12) {
                ColimaSectionHeader("Container", systemImage: "cube.box")

                LabeledContent("Image") {
                    ColimaTextField(
                        placeholder: "nginx:latest",
                        text: $config.image,
                        systemImage: "square.stack.3d.up",
                        monospaced: true
                    )
                    .frame(maxWidth: 360)
                }

                LabeledContent("Name (optional)") {
                    ColimaTextField(
                        placeholder: "my-container",
                        text: $config.name,
                        systemImage: "cube",
                        monospaced: true
                    )
                    .frame(maxWidth: 360)
                }
            }
        }
    }

    private var portsSection: some View {
        ColimaCard(padding: 14) {
            VStack(alignment: .leading, spacing: 10) {
                ColimaSectionHeader("Port Mappings", systemImage: "network") {
                    Button {
                        config.portMappings.append(PortMappingEntry())
                    } label: {
                        Label("Add port", systemImage: "plus")
                    }
                    .buttonStyle(ColimaSecondaryButtonStyle(compact: true))
                }

                if config.portMappings.isEmpty {
                    Text("No published ports.")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                } else {
                    ForEach($config.portMappings) { $mapping in
                        HStack(spacing: 8) {
                            ColimaTextField(
                                placeholder: "Host (e.g. 8080)",
                                text: $mapping.hostPort,
                                monospaced: true,
                                height: 30
                            )
                            Text(":")
                                .foregroundStyle(.secondary)
                            ColimaTextField(
                                placeholder: "Container (e.g. 80)",
                                text: $mapping.containerPort,
                                monospaced: true,
                                height: 30
                            )

                            ColimaIconButton(
                                systemName: "minus.circle",
                                size: 26,
                                tint: ColimaTheme.destructive,
                                filled: false,
                                accessibilityLabel: "Remove port mapping"
                            ) {
                                config.portMappings.removeAll { $0.id == mapping.id }
                            }
                        }
                    }
                }
            }
        }
    }

    private var envSection: some View {
        ColimaCard(padding: 14) {
            VStack(alignment: .leading, spacing: 10) {
                ColimaSectionHeader("Environment Variables", systemImage: "list.bullet.rectangle") {
                    Button {
                        config.envVars.append(EnvVarEntry())
                    } label: {
                        Label("Add variable", systemImage: "plus")
                    }
                    .buttonStyle(ColimaSecondaryButtonStyle(compact: true))
                }

                if config.envVars.isEmpty {
                    Text("No environment variables added.")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                } else {
                    ForEach($config.envVars) { $entry in
                        HStack(spacing: 8) {
                            ColimaTextField(
                                placeholder: "KEY",
                                text: $entry.key,
                                monospaced: true,
                                height: 30
                            )
                            Text("=")
                                .foregroundStyle(.secondary)
                            ColimaTextField(
                                placeholder: "value",
                                text: $entry.value,
                                monospaced: true,
                                height: 30
                            )

                            ColimaIconButton(
                                systemName: "minus.circle",
                                size: 26,
                                tint: ColimaTheme.destructive,
                                filled: false,
                                accessibilityLabel: "Remove environment variable"
                            ) {
                                config.envVars.removeAll { $0.id == entry.id }
                            }
                        }
                    }
                }
            }
        }
    }

    private var volumesSection: some View {
        ColimaCard(padding: 14) {
            VStack(alignment: .leading, spacing: 10) {
                ColimaSectionHeader("Volume Mounts", systemImage: "externaldrive") {
                    Button {
                        config.volumeMounts.append(VolumeMountEntry())
                    } label: {
                        Label("Add mount", systemImage: "plus")
                    }
                    .buttonStyle(ColimaSecondaryButtonStyle(compact: true))
                }

                if config.volumeMounts.isEmpty {
                    Text("No volume mounts added.")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                } else {
                    ForEach($config.volumeMounts) { $mount in
                        VStack(alignment: .leading, spacing: 8) {
                            HStack(spacing: 8) {
                                ColimaTextField(
                                    placeholder: "Host folder path",
                                    text: $mount.hostPath,
                                    monospaced: true,
                                    height: 30
                                )

                                Button {
                                    if let chosen = pickHostFolder() {
                                        mount.hostPath = chosen
                                    }
                                } label: {
                                    Label("Choose…", systemImage: "folder")
                                }
                                .buttonStyle(ColimaSecondaryButtonStyle(compact: true))

                                ColimaIconButton(
                                    systemName: "minus.circle",
                                    size: 26,
                                    tint: ColimaTheme.destructive,
                                    filled: false,
                                    accessibilityLabel: "Remove volume mount"
                                ) {
                                    config.volumeMounts.removeAll { $0.id == mount.id }
                                }
                            }

                            HStack(spacing: 10) {
                                ColimaTextField(
                                    placeholder: "Container path (e.g. /usr/share/nginx/html)",
                                    text: $mount.containerPath,
                                    monospaced: true,
                                    height: 30
                                )

                                HStack(spacing: 6) {
                                    ColimaCheckbox(
                                        isChecked: mount.readOnly,
                                        accessibilityLabel: "Mount read-only"
                                    ) {
                                        mount.readOnly.toggle()
                                    }
                                    Text("Read-only")
                                        .font(.caption.weight(.medium))
                                        .foregroundStyle(.secondary)
                                }
                            }
                        }
                        .padding(10)
                        .background(
                            RoundedRectangle(cornerRadius: 8, style: .continuous)
                                .fill(ColimaTheme.surface)
                        )
                        .overlay(
                            RoundedRectangle(cornerRadius: 8, style: .continuous)
                                .strokeBorder(ColimaTheme.border, lineWidth: 1)
                        )
                    }
                }
            }
        }
    }

    private var runtimeOptionsSection: some View {
        ColimaCard(padding: 14) {
            VStack(alignment: .leading, spacing: 10) {
                ColimaSectionHeader("Execution Options", systemImage: "slider.horizontal.3")

                LabeledContent("Restart policy") {
                    Picker("Restart policy", selection: $config.restartPolicy) {
                        ForEach(RestartPolicy.allCases) { policy in
                            Text(policy.rawValue).tag(policy)
                        }
                    }
                    .labelsHidden()
                    .frame(maxWidth: 220)
                }

                Toggle("Run detached (-d)", isOn: $config.detached)
                    .toggleStyle(.switch)
                    .controlSize(.small)
                    .tint(ColimaTheme.accent)

                Toggle("Auto-remove when container exits (--rm)", isOn: $config.autoRemove)
                    .toggleStyle(.switch)
                    .controlSize(.small)
                    .tint(ColimaTheme.accent)
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        }
    }

    @ViewBuilder
    private var validationSection: some View {
        if !validationErrors.isEmpty {
            VStack(alignment: .leading, spacing: 6) {
                ForEach(Array(validationErrors.enumerated()), id: \.offset) { _, message in
                    HStack(alignment: .top, spacing: 8) {
                        Image(systemName: "exclamationmark.circle.fill")
                            .foregroundStyle(ColimaTheme.destructive)
                            .accessibilityHidden(true)
                        Text(message)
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

            Button {
                submitRun()
            } label: {
                if isSubmitting {
                    ProgressView()
                        .controlSize(.small)
                } else {
                    Text("Run")
                }
            }
            .buttonStyle(ColimaPrimaryButtonStyle())
            .disabled(!canRun)
        }
        .padding(.horizontal, 20)
        .padding(.vertical, 12)
        .background(ColimaTheme.surface)
    }

    // MARK: - Actions

    private func pickHostFolder() -> String? {
        let panel = NSOpenPanel()
        panel.canChooseDirectories = true
        panel.canChooseFiles = false
        panel.allowsMultipleSelection = false
        panel.prompt = "Select"
        return panel.runModal() == .OK ? panel.url?.path : nil
    }

    private func submitRun() {
        isSubmitting = true
        let submittedConfig = config
        Task {
            let succeeded = await imageStore.runContainer(submittedConfig)
            isSubmitting = false
            if succeeded {
                await containerStore.refresh()
                imageStore.syncInUse(activeContainerImages: containerStore.activeContainerImages)
                dismiss()
            }
        }
    }
}
