import AppKit
import SwiftUI

/// Centerpiece onboarding card shown when the `colima` CLI binary cannot be located on the user's system.
struct OnboardingView: View {
    @Bindable var store: ProfileStore
    @Bindable var settings: AppSettings

    @State private var showCustomPath = false

    private let installCommand = "brew install colima docker"

    var body: some View {
        ColimaCard(padding: 24, glowTint: ColimaTheme.accent) {
            VStack(alignment: .leading, spacing: 18) {
                HStack(spacing: 14) {
                    ColimaBrandMark(size: 56)

                    VStack(alignment: .leading, spacing: 4) {
                        Text("Welcome to Colima UI")
                            .font(.system(.title2, design: .rounded).weight(.bold))
                        Text("Install Colima and Docker CLI via Homebrew to provision Linux containers on macOS.")
                            .font(.subheadline)
                            .foregroundStyle(.secondary)
                    }
                }

                VStack(alignment: .leading, spacing: 10) {
                    setupStepHeader(number: "1", title: "Install Colima & Docker CLI")

                    ColimaCommandPreviewBox(
                        command: installCommand,
                        copyAccessibilityLabel: "Copy install command"
                    )
                }

                VStack(alignment: .leading, spacing: 10) {
                    DisclosureGroup(isExpanded: $showCustomPath) {
                        VStack(alignment: .leading, spacing: 8) {
                            ColimaTextField(
                                placeholder: "/opt/homebrew/bin/colima",
                                text: $settings.colimaPathOverride,
                                systemImage: "terminal",
                                monospaced: true
                            )
                            Text("Leave empty to search default Homebrew paths (/opt/homebrew/bin, /usr/local/bin).")
                                .font(.caption)
                                .foregroundStyle(.secondary)
                        }
                        .padding(.top, 8)
                    } label: {
                        setupStepHeader(number: "2", title: "Custom Binary Path (Optional)")
                    }
                }

                Divider()

                HStack(spacing: 12) {
                    setupStepHeader(number: "3", title: "Verify installation when ready")
                    Spacer()
                    Button {
                        Task {
                            await store.refresh()
                        }
                    } label: {
                        Label("Verify Installation", systemImage: "arrow.clockwise")
                    }
                    .buttonStyle(ColimaPrimaryButtonStyle())
                }
            }
        }
        .frame(maxWidth: 540)
        .padding(24)
    }

    private func setupStepHeader(number: String, title: String) -> some View {
        HStack(spacing: 8) {
            Text(number)
                .font(.caption2.weight(.bold).monospacedDigit())
                .foregroundStyle(ColimaTheme.accent)
                .frame(width: 20, height: 20)
                .background(Circle().fill(ColimaTheme.accent.opacity(0.16)))
                .overlay(Circle().strokeBorder(ColimaTheme.accent.opacity(0.32), lineWidth: 1))

            Text(title)
                .font(.subheadline.weight(.semibold))
        }
    }
}
