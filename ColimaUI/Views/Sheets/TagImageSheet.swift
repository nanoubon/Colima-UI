import SwiftUI

/// Modal sheet for tagging an existing image with a validated `repo[:tag]` reference.
struct TagImageSheet: View {
    let image: DockerImage
    @Bindable var imageStore: ImageStore

    @Environment(\.dismiss) private var dismiss
    @State private var targetReference: String = ""
    @State private var isSubmitting = false

    private var sourceReference: String {
        image.isDangling ? image.id : image.displayReference
    }

    private var trimmedTarget: String {
        targetReference.trimmingCharacters(in: .whitespacesAndNewlines)
    }

    private var isTargetValid: Bool {
        ImageTagValidator.isValid(trimmedTarget)
    }

    private var showValidationHint: Bool {
        !trimmedTarget.isEmpty && !isTargetValid
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            HStack(spacing: 12) {
                ColimaIconBadge(systemName: "tag.fill", tint: ColimaTheme.accent, size: 38, glow: true)

                VStack(alignment: .leading, spacing: 2) {
                    Text("Tag Image")
                        .font(.system(.headline, design: .rounded).weight(.bold))
                    Text("Create a new repository and optional tag pointing to this image.")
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
                        endRadius: 240
                    )
                }
            )

            Divider()

            VStack(alignment: .leading, spacing: 14) {
                ColimaCard(padding: 16) {
                    VStack(alignment: .leading, spacing: 12) {
                        LabeledContent("Source") {
                            VStack(alignment: .trailing, spacing: 3) {
                                Text(image.displayReference)
                                    .font(.system(.body, design: .monospaced).weight(.medium))
                                Text(image.shortID)
                                    .font(.system(.caption, design: .monospaced))
                                    .foregroundStyle(.secondary)
                            }
                        }

                        Divider()

                        LabeledContent("Target (repo[:tag])") {
                            ColimaTextField(
                                placeholder: "myrepo/app:v1.0",
                                text: $targetReference,
                                systemImage: "tag",
                                monospaced: true
                            ) {
                                if isTargetValid && !isSubmitting {
                                    submitTag()
                                }
                            }
                            .frame(maxWidth: 270)
                        }
                    }
                }

                if showValidationHint {
                    ColimaNoticeBanner(
                        kind: .error,
                        message: "Enter a valid reference in repo[:tag] format using lowercase repository characters."
                    )
                }
            }
            .padding(20)
            .background(ColimaTheme.canvasBackground)

            Divider()

            HStack(spacing: 10) {
                Spacer()

                Button("Cancel") {
                    dismiss()
                }
                .buttonStyle(ColimaSecondaryButtonStyle())
                .keyboardShortcut(.cancelAction)

                Button("Tag") {
                    submitTag()
                }
                .buttonStyle(ColimaPrimaryButtonStyle())
                .disabled(!isTargetValid || isSubmitting || imageStore.isInFlight(sourceReference))
            }
            .padding(.horizontal, 20)
            .padding(.vertical, 12)
            .background(ColimaTheme.surface)
        }
        .frame(width: 490)
    }

    private func submitTag() {
        isSubmitting = true
        let target = trimmedTarget
        Task {
            await imageStore.tag(source: sourceReference, target: target)
            isSubmitting = false
            if imageStore.lastError == nil {
                dismiss()
            }
        }
    }
}
