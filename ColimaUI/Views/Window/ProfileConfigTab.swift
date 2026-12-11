import SwiftUI

/// Displays and edits `~/.colima/<profile>/colima.yaml` inside an obsidian YAML studio frame.
struct ProfileConfigTab: View {
    let profile: ColimaProfile
    @Bindable var store: ProfileStore

    @State private var yamlText = ""
    @State private var loadedText = ""
    @State private var isLoading = false
    @State private var isSaving = false
    @State private var loadError: String?
    @State private var showRestartBanner = false

    private var hasUnsavedChanges: Bool {
        yamlText != loadedText
    }

    private var configPath: String {
        store.configFileURL(for: profile.name).path
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            if showRestartBanner {
                HStack(spacing: 12) {
                    ColimaIconBadge(systemName: "arrow.triangle.2.circlepath", tint: ColimaTheme.accent, size: 30)

                    VStack(alignment: .leading, spacing: 2) {
                        Text("Configuration saved")
                            .font(.subheadline.weight(.semibold))
                        Text("Restart '\(profile.name)' to apply changes written to colima.yaml.")
                            .font(.caption)
                            .foregroundStyle(.secondary)
                    }

                    Spacer()

                    if profile.isRunning {
                        Button("Restart Profile") {
                            showRestartBanner = false
                            store.selectedProfileTab = .logs
                            Task { await store.restart(profile: profile.name) }
                        }
                        .buttonStyle(ColimaPrimaryButtonStyle(compact: true))
                        .disabled(store.isInFlight(profile.name))
                    }
                }
                .padding(12)
                .background(
                    RoundedRectangle(cornerRadius: 11, style: .continuous)
                        .fill(ColimaTheme.accent.opacity(0.12))
                )
                .overlay(
                    RoundedRectangle(cornerRadius: 11, style: .continuous)
                        .strokeBorder(ColimaTheme.accent.opacity(0.32), lineWidth: 1)
                )
            }

            if let loadError {
                ColimaNoticeBanner(
                    kind: .error,
                    message: loadError,
                    showCopy: true,
                    copyAccessibilityLabel: "Copy config error"
                )
            }

            VStack(spacing: 0) {
                HStack(spacing: 10) {
                    HStack(spacing: 6) {
                        Circle().fill(Color(red: 0xFF / 255.0, green: 0x5F / 255.0, blue: 0x56 / 255.0).opacity(0.85)).frame(width: 9, height: 9)
                        Circle().fill(Color(red: 0xFF / 255.0, green: 0xBD / 255.0, blue: 0x2E / 255.0).opacity(0.85)).frame(width: 9, height: 9)
                        Circle().fill(Color(red: 0x27 / 255.0, green: 0xC9 / 255.0, blue: 0x3F / 255.0).opacity(0.85)).frame(width: 9, height: 9)
                    }
                    .accessibilityHidden(true)

                    Image(systemName: "doc.text.fill")
                        .font(.caption)
                        .foregroundStyle(ColimaTheme.accentCyan)
                        .accessibilityHidden(true)

                    Text(configPath)
                        .font(.system(.caption, design: .monospaced).weight(.medium))
                        .foregroundStyle(Color.white.opacity(0.8))
                        .lineLimit(1)
                        .truncationMode(.middle)
                        .textSelection(.enabled)

                    ColimaCopyButton(
                        textToCopy: configPath,
                        accessibilityLabel: "Copy colima.yaml path",
                        onDarkSurface: true
                    )

                    if hasUnsavedChanges {
                        HStack(spacing: 5) {
                            Circle()
                                .fill(ColimaTheme.warningDot)
                                .frame(width: 6, height: 6)
                                .accessibilityHidden(true)
                            Text("Unsaved")
                                .font(.caption2.weight(.semibold))
                                .foregroundStyle(ColimaTheme.warningText)
                        }
                        .padding(.horizontal, 8)
                        .padding(.vertical, 3)
                        .background(Capsule().fill(ColimaTheme.warningFill))
                    }

                    Spacer()

                    Button {
                        store.configDrafts[profile.name] = nil
                        Task { await reloadConfig() }
                    } label: {
                        Label("Reload", systemImage: "arrow.clockwise")
                            .font(.caption.weight(.medium))
                            .foregroundStyle(Color.white.opacity(0.88))
                            .padding(.horizontal, 10)
                            .frame(height: 28)
                            .background(RoundedRectangle(cornerRadius: 7, style: .continuous).fill(Color.white.opacity(0.08)))
                            .overlay(RoundedRectangle(cornerRadius: 7, style: .continuous).strokeBorder(Color.white.opacity(0.14), lineWidth: 1))
                    }
                    .buttonStyle(.plain)
                    .disabled(isLoading || isSaving)

                    Button {
                        Task { await saveConfig() }
                    } label: {
                        Label("Save", systemImage: "square.and.arrow.down")
                    }
                    .buttonStyle(ColimaPrimaryButtonStyle(compact: true))
                    .disabled(isLoading || isSaving || !hasUnsavedChanges)
                }
                .padding(.horizontal, 14)
                .padding(.vertical, 9)
                .background(ColimaTheme.consoleHeader)

                Divider()
                    .background(ColimaTheme.consoleBorder)

                ZStack {
                    TextEditor(text: $yamlText)
                        .disabled(isLoading)
                        .font(.system(.body, design: .monospaced))
                        .foregroundStyle(ColimaTheme.consoleBodyText)
                        .scrollContentBackground(.hidden)
                        .padding(14)
                        .background(ColimaTheme.consoleBackground)
                        .environment(\.colorScheme, .dark)

                    if isLoading {
                        ProgressView("Loading colima.yaml…")
                            .colorScheme(.dark)
                    }
                }
                .frame(maxWidth: .infinity, maxHeight: .infinity)
            }
            .background(
                RoundedRectangle(cornerRadius: ColimaMetrics.cardRadius, style: .continuous)
                    .fill(ColimaTheme.consoleBackground)
            )
            .overlay(
                RoundedRectangle(cornerRadius: ColimaMetrics.cardRadius, style: .continuous)
                    .strokeBorder(ColimaTheme.consoleBorder, lineWidth: 1)
            )
            .clipShape(RoundedRectangle(cornerRadius: ColimaMetrics.cardRadius, style: .continuous))
            .shadow(color: Color.black.opacity(0.24), radius: 10, x: 0, y: 3)
        }
        .padding(20)
        .task(id: profile.name) {
            showRestartBanner = false
            await reloadConfig()
        }
        .onChange(of: yamlText) { _, newValue in
            // While loading, yamlText may still hold the previous profile's text; don't file it under this one.
            guard !isLoading else { return }
            // Keep unsaved edits in the store so they survive tab switches (this view's @State does not).
            store.configDrafts[profile.name] = newValue == loadedText ? nil : newValue
        }
    }

    private func reloadConfig() async {
        isLoading = true
        loadError = nil
        defer { isLoading = false }

        do {
            let contents = try await store.readConfig(for: profile.name)
            loadedText = contents
            yamlText = store.configDrafts[profile.name] ?? contents
        } catch {
            loadedText = ""
            yamlText = store.configDrafts[profile.name] ?? ""
            loadError = "Unable to read colima.yaml: \(error.localizedDescription)"
        }
    }

    private func saveConfig() async {
        isSaving = true
        loadError = nil
        defer { isSaving = false }

        do {
            try await store.writeConfig(yamlText, for: profile.name)
            loadedText = yamlText
            store.configDrafts[profile.name] = nil
            showRestartBanner = true
        } catch {
            loadError = "Failed to save colima.yaml: \(error.localizedDescription)"
        }
    }
}
