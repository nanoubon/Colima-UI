import SwiftUI

/// Confirmation configuration for destructive operations across profiles, containers, and images.
enum DestructiveConfirmation: Identifiable, Sendable {
    case standard(
        id: UUID = UUID(),
        title: String,
        message: String,
        confirmLabel: String
    )
    case strong(
        id: UUID = UUID(),
        title: String,
        message: String,
        requiredText: String,
        confirmLabel: String
    )

    var id: UUID {
        switch self {
        case .standard(let id, _, _, _):
            return id
        case .strong(let id, _, _, _, _):
            return id
        }
    }

    var title: String {
        switch self {
        case .standard(_, let title, _, _):
            return title
        case .strong(_, let title, _, _, _):
            return title
        }
    }

    var message: String {
        switch self {
        case .standard(_, _, let message, _):
            return message
        case .strong(_, _, let message, _, _):
            return message
        }
    }

    var confirmLabel: String {
        switch self {
        case .standard(_, _, _, let confirmLabel):
            return confirmLabel
        case .strong(_, _, _, _, let confirmLabel):
            return confirmLabel
        }
    }

    var requiredText: String? {
        switch self {
        case .standard:
            return nil
        case .strong(_, _, _, let requiredText, _):
            return requiredText
        }
    }
}

/// Reusable confirmation sheet supporting standard and verbatim-typed strong confirmations.
struct ConfirmDestructiveSheet: View {
    let confirmation: DestructiveConfirmation
    let onConfirm: () -> Void
    let onCancel: () -> Void

    @Environment(\.dismiss) private var dismiss
    @State private var typedText = ""

    private var canConfirm: Bool {
        guard let required = confirmation.requiredText else {
            return true
        }
        return typedText == required
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            VStack(alignment: .leading, spacing: 16) {
                HStack(alignment: .top, spacing: 14) {
                    ColimaIconBadge(
                        systemName: "exclamationmark.triangle.fill",
                        tint: ColimaTheme.destructive,
                        size: 42,
                        glow: true
                    )

                    VStack(alignment: .leading, spacing: 6) {
                        Text(confirmation.title)
                            .font(.system(.headline, design: .rounded).weight(.bold))
                        Text(confirmation.message)
                            .font(.subheadline)
                            .foregroundStyle(.secondary)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                }

                if let requiredText = confirmation.requiredText {
                    VStack(alignment: .leading, spacing: 8) {
                        Text("Type **\(requiredText)** to confirm:")
                            .font(.subheadline)

                        ColimaTextField(
                            placeholder: requiredText,
                            text: $typedText,
                            systemImage: "exclamationmark.shield",
                            monospaced: true
                        )
                    }
                    .padding(12)
                    .background(
                        RoundedRectangle(cornerRadius: 9, style: .continuous)
                            .fill(ColimaTheme.destructiveFill)
                    )
                    .overlay(
                        RoundedRectangle(cornerRadius: 9, style: .continuous)
                            .strokeBorder(ColimaTheme.destructive.opacity(0.28), lineWidth: 1)
                    )
                }
            }
            .padding(20)
            .background(ColimaTheme.canvasBackground)

            Divider()

            HStack(spacing: 10) {
                Spacer()

                Button("Cancel") {
                    onCancel()
                    dismiss()
                }
                .buttonStyle(ColimaSecondaryButtonStyle())
                .keyboardShortcut(.cancelAction)

                Button(confirmation.confirmLabel) {
                    onConfirm()
                    dismiss()
                }
                .buttonStyle(ColimaDestructiveButtonStyle(prominent: true))
                .disabled(!canConfirm)
            }
            .padding(.horizontal, 20)
            .padding(.vertical, 12)
            .background(ColimaTheme.surface)
        }
        .frame(width: 460)
    }
}
