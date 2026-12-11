import AppKit
import SwiftUI

/// Obsidian monospace console streaming Colima profile lifecycle output with terminal header chrome and line numbers.
struct ProfileLogsTab: View {
    let profile: ColimaProfile
    @Bindable var store: ProfileStore

    private var lines: [String] {
        store.logsByProfile[profile.name] ?? []
    }

    private var isInFlight: Bool {
        store.isInFlight(profile.name)
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            VStack(spacing: 0) {
                ColimaTerminalHeader(
                    title: "colima — \(profile.name) (\(lines.count) lines)",
                    isStreaming: isInFlight
                ) {
                    if isInFlight {
                        Button {
                            store.cancelAction(for: profile.name)
                        } label: {
                            Label("Cancel", systemImage: "stop.circle")
                        }
                        .buttonStyle(ColimaDestructiveButtonStyle(compact: true))
                    }

                    ColimaCopyButton(
                        textToCopy: lines.joined(separator: "\n"),
                        accessibilityLabel: "Copy profile logs",
                        title: "Copy",
                        onDarkSurface: true
                    )
                    .disabled(lines.isEmpty)

                    ColimaIconButton(
                        systemName: "trash",
                        size: 28,
                        onDarkSurface: true,
                        accessibilityLabel: "Clear profile logs"
                    ) {
                        store.clearLogs(for: profile.name)
                    }
                    .disabled(lines.isEmpty)
                }

                Divider()
                    .background(ColimaTheme.consoleBorder)

                ScrollViewReader { proxy in
                    ScrollView {
                        if lines.isEmpty {
                            VStack(alignment: .leading, spacing: 6) {
                                Text("No output yet.")
                                    .font(.system(.callout, design: .monospaced).weight(.medium))
                                    .foregroundStyle(Color.white.opacity(0.76))
                                Text("Start or restart '\(profile.name)' to stream live VM provisioning output.")
                                    .font(.system(.caption, design: .monospaced))
                                    .foregroundStyle(Color.white.opacity(0.45))
                            }
                            .frame(maxWidth: .infinity, alignment: .leading)
                            .padding(16)
                        } else {
                            LazyVStack(alignment: .leading, spacing: 4) {
                                ForEach(Array(lines.enumerated()), id: \.offset) { index, line in
                                    HStack(alignment: .firstTextBaseline, spacing: 10) {
                                        Text("\(index + 1)")
                                            .font(.system(.caption2, design: .monospaced).monospacedDigit())
                                            .foregroundStyle(Color.white.opacity(0.28))
                                            .frame(width: 28, alignment: .trailing)
                                            .accessibilityHidden(true)

                                        ColimaConsoleLineText(
                                            line: line,
                                            font: .system(.callout, design: .monospaced)
                                        )
                                    }
                                    .id(index)
                                }
                            }
                            .padding(16)
                        }
                    }
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
                    .onChange(of: lines.count) { _, newCount in
                        if newCount > 0 {
                            proxy.scrollTo(newCount - 1, anchor: .bottom)
                        }
                    }
                }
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
    }
}
