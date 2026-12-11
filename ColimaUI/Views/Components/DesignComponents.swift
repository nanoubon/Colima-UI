import AppKit
import SwiftUI

// MARK: - Brand Mark

/// Renders the custom Colima UI app icon inside headers, onboarding, and settings.
struct ColimaBrandMark: View {
    var size: CGFloat = 32

    var body: some View {
        Group {
            if let nsImage = NSImage(named: "BrandIcon") {
                Image(nsImage: nsImage)
                    .resizable()
                    .interpolation(.high)
                    .aspectRatio(contentMode: .fill)
                    .frame(width: size, height: size)
                    .clipShape(RoundedRectangle(cornerRadius: size * 0.24, style: .continuous))
                    .overlay(
                        RoundedRectangle(cornerRadius: size * 0.24, style: .continuous)
                            .strokeBorder(Color.white.opacity(0.22), lineWidth: 1)
                    )
                    .shadow(color: ColimaTheme.accent.opacity(0.25), radius: max(2, size * 0.16), x: 0, y: max(1, size * 0.06))
            } else {
                ColimaIconBadge(systemName: "shippingbox.fill", tint: ColimaTheme.accent, size: size)
            }
        }
        .accessibilityHidden(true)
    }
}

// MARK: - Unified Button Styles & Icon Buttons

/// Vibrant cobalt-to-azure primary CTA button with specular highlight and ambient glow.
struct ColimaPrimaryButtonStyle: ButtonStyle {
    var compact: Bool = false

    @Environment(\.isEnabled) private var isEnabled
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @State private var isHovered = false

    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .font(compact ? .caption.weight(.semibold) : .subheadline.weight(.semibold))
            .lineLimit(1)
            .fixedSize(horizontal: true, vertical: false)
            .foregroundStyle(Color.white)
            .padding(.horizontal, compact ? 11 : 14)
            .frame(height: compact ? 28 : 32)
            .background(
                RoundedRectangle(cornerRadius: 8, style: .continuous)
                    .fill(
                        LinearGradient(
                            colors: gradientColors(isPressed: configuration.isPressed),
                            startPoint: .topLeading,
                            endPoint: .bottomTrailing
                        )
                    )
            )
            .overlay(
                RoundedRectangle(cornerRadius: 8, style: .continuous)
                    .strokeBorder(
                        LinearGradient(
                            colors: [Color.white.opacity(0.28), Color.white.opacity(0.08)],
                            startPoint: .top,
                            endPoint: .bottom
                        ),
                        lineWidth: 1
                    )
            )
            .shadow(color: ColimaTheme.accent.opacity(isEnabled ? (isHovered ? 0.36 : 0.22) : 0), radius: isHovered ? 8 : 5, x: 0, y: 2)
            .opacity(isEnabled ? 1.0 : 0.45)
            .animation(reduceMotion ? nil : .easeOut(duration: 0.14), value: isHovered)
            .onHover { isHovered = $0 }
    }

    private func gradientColors(isPressed: Bool) -> [Color] {
        if isPressed {
            return [ColimaTheme.accent.opacity(0.84), ColimaTheme.accentCyan.opacity(0.76)]
        }
        if isHovered && isEnabled {
            return [ColimaTheme.accent, ColimaTheme.accentCyan.opacity(0.90)]
        }
        return [ColimaTheme.accent, ColimaTheme.accent.opacity(0.82)]
    }
}

/// Machined glass secondary button matching primary button heights.
struct ColimaSecondaryButtonStyle: ButtonStyle {
    var compact: Bool = false
    var tint: Color? = nil

    @Environment(\.isEnabled) private var isEnabled
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @State private var isHovered = false

    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .font(compact ? .caption.weight(.medium) : .subheadline.weight(.medium))
            .foregroundStyle(tint ?? Color.primary)
            .padding(.horizontal, compact ? 10 : 12)
            .frame(height: compact ? 28 : 32)
            .background(
                RoundedRectangle(cornerRadius: 8, style: .continuous)
                    .fill(
                        LinearGradient(
                            colors: [
                                configuration.isPressed || (isHovered && isEnabled) ? ColimaTheme.surfaceHover : ColimaTheme.surfaceElevated,
                                ColimaTheme.surfaceBottom,
                            ],
                            startPoint: .top,
                            endPoint: .bottom
                        )
                    )
            )
            .overlay(
                RoundedRectangle(cornerRadius: 8, style: .continuous)
                    .strokeBorder(
                        LinearGradient(
                            colors: [isHovered && isEnabled ? ColimaTheme.borderStrong : ColimaTheme.specularTop, ColimaTheme.border],
                            startPoint: .top,
                            endPoint: .bottom
                        ),
                        lineWidth: 1
                    )
            )
            .opacity(isEnabled ? 1.0 : 0.45)
            .animation(reduceMotion ? nil : .easeOut(duration: 0.12), value: isHovered)
            .onHover { isHovered = $0 }
    }
}

/// Destructive button supporting subtle tinted or prominent solid crimson styles.
struct ColimaDestructiveButtonStyle: ButtonStyle {
    var compact: Bool = false
    var prominent: Bool = false

    @Environment(\.isEnabled) private var isEnabled
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @State private var isHovered = false

    func makeBody(configuration: Configuration) -> some View {
        let fg: Color = prominent ? .white : ColimaTheme.destructive
        let bg: Color = {
            if prominent {
                return configuration.isPressed ? ColimaTheme.destructiveButton.opacity(0.84) : ColimaTheme.destructiveButton
            }
            return (configuration.isPressed || (isHovered && isEnabled))
                ? ColimaTheme.destructive.opacity(0.20)
                : ColimaTheme.destructiveFill
        }()
        let border: Color = prominent ? Color.white.opacity(0.18) : ColimaTheme.destructive.opacity(0.32)

        return configuration.label
            .font(compact ? .caption.weight(.semibold) : .subheadline.weight(.semibold))
            .foregroundStyle(fg)
            .padding(.horizontal, compact ? 10 : 12)
            .frame(height: compact ? 28 : 32)
            .background(
                RoundedRectangle(cornerRadius: 8, style: .continuous)
                    .fill(bg)
            )
            .overlay(
                RoundedRectangle(cornerRadius: 8, style: .continuous)
                    .strokeBorder(border, lineWidth: 1)
            )
            .opacity(isEnabled ? 1.0 : 0.45)
            .animation(reduceMotion ? nil : .easeOut(duration: 0.12), value: isHovered)
            .onHover { isHovered = $0 }
    }
}

/// Crisp fixed-size square icon button preventing oversized bordered control padding.
struct ColimaIconButton: View {
    let systemName: String
    var size: CGFloat = 28
    var tint: Color = .primary
    var filled: Bool = true
    var isDestructive: Bool = false
    var onDarkSurface: Bool = false
    let accessibilityLabel: String
    let action: () -> Void

    @Environment(\.isEnabled) private var isEnabled
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @State private var isHovered = false

    var body: some View {
        Button(action: action) {
            Image(systemName: systemName)
                .font(.system(size: size <= 26 ? 11.5 : 13, weight: .semibold))
                .foregroundStyle(foregroundColor)
                .frame(width: size, height: size)
                .background(
                    RoundedRectangle(cornerRadius: size <= 26 ? 6 : 8, style: .continuous)
                        .fill(backgroundColor)
                )
                .overlay(
                    RoundedRectangle(cornerRadius: size <= 26 ? 6 : 8, style: .continuous)
                        .strokeBorder(borderColor, lineWidth: 1)
                )
                .contentShape(RoundedRectangle(cornerRadius: size <= 26 ? 6 : 8, style: .continuous))
        }
        .buttonStyle(.plain)
        .opacity(isEnabled ? 1.0 : 0.45)
        .accessibilityLabel(accessibilityLabel)
        .animation(reduceMotion ? nil : .easeOut(duration: 0.12), value: isHovered)
        .onHover { isHovered = $0 }
    }

    private var foregroundColor: Color {
        if isDestructive {
            return ColimaTheme.destructive
        }
        if onDarkSurface {
            return Color.white.opacity(0.88)
        }
        return tint
    }

    private var backgroundColor: Color {
        if onDarkSurface {
            return isHovered && isEnabled ? Color.white.opacity(0.14) : (filled ? Color.white.opacity(0.08) : Color.clear)
        }
        if isDestructive && filled {
            return isHovered && isEnabled ? ColimaTheme.destructive.opacity(0.20) : ColimaTheme.destructiveFill
        }
        if !filled {
            return isHovered && isEnabled ? ColimaTheme.surfaceHover : Color.clear
        }
        return isHovered && isEnabled ? ColimaTheme.surfaceHover : ColimaTheme.surfaceElevated
    }

    private var borderColor: Color {
        if onDarkSurface {
            return filled ? Color.white.opacity(0.14) : Color.clear
        }
        if isDestructive && filled {
            return ColimaTheme.destructive.opacity(0.30)
        }
        if !filled {
            return isHovered && isEnabled ? ColimaTheme.border : Color.clear
        }
        return isHovered && isEnabled ? ColimaTheme.borderStrong : ColimaTheme.border
    }
}

// MARK: - Sapphire Glass Elevated Card

/// Machined Sapphire Glass surface card with vertical depth fill, top specular highlight, and optional glow tint.
struct ColimaCard<Content: View>: View {
    var padding: CGFloat = 16
    var cornerRadius: CGFloat = ColimaMetrics.cardRadius
    var interactiveHover: Bool = false
    var glowTint: Color? = nil
    @ViewBuilder let content: () -> Content

    @Environment(\.colorScheme) private var colorScheme
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @State private var isHovered = false

    var body: some View {
        content()
            .padding(padding)
            .background(
                ZStack(alignment: .topLeading) {
                    RoundedRectangle(cornerRadius: cornerRadius, style: .continuous)
                        .fill(
                            LinearGradient(
                                colors: [ColimaTheme.surface, ColimaTheme.surfaceBottom],
                                startPoint: .top,
                                endPoint: .bottom
                            )
                        )

                    if let glowTint {
                        RoundedRectangle(cornerRadius: cornerRadius, style: .continuous)
                            .fill(
                                RadialGradient(
                                    colors: [glowTint.opacity(colorScheme == .dark ? 0.14 : 0.08), .clear],
                                    center: .topTrailing,
                                    startRadius: 4,
                                    endRadius: 190
                                )
                            )
                    }
                }
            )
            .overlay(
                RoundedRectangle(cornerRadius: cornerRadius, style: .continuous)
                    .strokeBorder(
                        LinearGradient(
                            colors: [
                                interactiveHover && isHovered ? ColimaTheme.borderStrong : ColimaTheme.specularTop,
                                ColimaTheme.border,
                            ],
                            startPoint: .top,
                            endPoint: .bottom
                        ),
                        lineWidth: 1
                    )
            )
            .shadow(
                color: Color.black.opacity(colorScheme == .light ? (interactiveHover && isHovered ? 0.08 : 0.04) : 0.24),
                radius: interactiveHover && isHovered ? 12 : 6,
                x: 0,
                y: 2
            )
            .animation(reduceMotion ? nil : .easeOut(duration: 0.15), value: isHovered)
            .onHover { hovering in
                if interactiveHover {
                    isHovered = hovering
                }
            }
    }
}

// MARK: - Icon Badge

/// Tinted squircle icon container with optional soft halo for hero headers and telemetry cards.
struct ColimaIconBadge: View {
    let systemName: String
    var tint: Color = ColimaTheme.accent
    var size: CGFloat = 34
    var glow: Bool = false

    var body: some View {
        ZStack {
            RoundedRectangle(cornerRadius: size * 0.28, style: .continuous)
                .fill(
                    LinearGradient(
                        colors: [tint.opacity(0.26), tint.opacity(0.09)],
                        startPoint: .topLeading,
                        endPoint: .bottomTrailing
                    )
                )
            RoundedRectangle(cornerRadius: size * 0.28, style: .continuous)
                .strokeBorder(tint.opacity(0.36), lineWidth: 1)

            Image(systemName: systemName)
                .font(.system(size: size * 0.44, weight: .semibold))
                .foregroundStyle(tint)
        }
        .frame(width: size, height: size)
        .shadow(color: glow ? tint.opacity(0.32) : .clear, radius: glow ? 10 : 0, x: 0, y: 2)
        .accessibilityHidden(true)
    }
}

// MARK: - Radial Arc Gauge & Stat / Telemetry Cards

/// 270-degree instrumentation arc gauge displaying resource allocation percentage.
struct ColimaRadialGauge: View {
    let fraction: Double
    let centerText: String
    var tint: Color = ColimaTheme.accent
    var secondaryTint: Color = ColimaTheme.accentCyan
    var size: CGFloat = 56
    var lineWidth: CGFloat = 6

    private var clamped: Double {
        min(1.0, max(0.0, fraction))
    }

    var body: some View {
        ZStack {
            Circle()
                .trim(from: 0, to: 0.75)
                .stroke(ColimaTheme.surfaceInset, style: StrokeStyle(lineWidth: lineWidth, lineCap: .round))
                .rotationEffect(.degrees(135))

            Circle()
                .trim(from: 0, to: max(0.03, clamped) * 0.75)
                .stroke(
                    LinearGradient(
                        colors: [tint, secondaryTint],
                        startPoint: .leading,
                        endPoint: .trailing
                    ),
                    style: StrokeStyle(lineWidth: lineWidth, lineCap: .round)
                )
                .rotationEffect(.degrees(135))

            Text(centerText)
                .font(.system(size: size * 0.22, weight: .bold, design: .rounded).monospacedDigit())
                .foregroundStyle(.primary)
        }
        .frame(width: size, height: size)
        .accessibilityHidden(true)
    }
}

/// Metric summary tile with tinted icon badge and tabular monospaced numeric display.
struct ColimaStatCard: View {
    let title: String
    let value: String
    var subtitle: String?
    let systemImage: String
    var tint: Color = ColimaTheme.accent

    var body: some View {
        ColimaCard(padding: 14, interactiveHover: true, glowTint: tint) {
            VStack(alignment: .leading, spacing: 10) {
                HStack(spacing: 8) {
                    ColimaIconBadge(systemName: systemImage, tint: tint, size: 28)

                    Text(title)
                        .font(.caption.weight(.semibold))
                        .foregroundStyle(.secondary)
                        .textCase(.uppercase)
                        .tracking(0.4)

                    Spacer(minLength: 0)
                }

                Text(value)
                    .font(.system(.title3, design: .rounded).weight(.bold).monospacedDigit())
                    .lineLimit(1)
                    .minimumScaleFactor(0.75)

                if let subtitle, !subtitle.isEmpty {
                    Text(subtitle)
                        .font(.caption)
                        .foregroundStyle(.secondary)
                        .lineLimit(1)
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        }
    }
}

/// Instrumentation Bento card pairing rounded KPI numerals with radial arc gauges or runtime status pills.
struct ColimaResourceGaugeCard: View {
    let title: String
    let value: String
    var subtitle: String?
    var ratioBadge: String?
    var fraction: Double?
    let systemImage: String
    var tint: Color = ColimaTheme.accent
    var secondaryTint: Color = ColimaTheme.accentCyan

    var body: some View {
        ColimaCard(padding: 14, interactiveHover: true, glowTint: tint) {
            if let fraction {
                HStack(alignment: .center, spacing: 8) {
                    VStack(alignment: .leading, spacing: 5) {
                        HStack(spacing: 5) {
                            Image(systemName: systemImage)
                                .font(.caption2.weight(.semibold))
                                .foregroundStyle(tint)
                                .accessibilityHidden(true)

                            Text(title)
                                .font(.caption2.weight(.bold))
                                .foregroundStyle(.secondary)
                                .textCase(.uppercase)
                                .tracking(0.5)
                                .lineLimit(1)
                                .fixedSize(horizontal: true, vertical: false)
                        }

                        Text(value)
                            .font(.system(.title2, design: .rounded).weight(.bold).monospacedDigit())
                            .lineLimit(1)
                            .minimumScaleFactor(0.75)

                        if let subtitle, !subtitle.isEmpty {
                            Text(subtitle)
                                .font(.caption)
                                .foregroundStyle(.secondary)
                                .lineLimit(1)
                                .minimumScaleFactor(0.85)
                        }
                    }

                    Spacer(minLength: 2)

                    ColimaRadialGauge(
                        fraction: fraction,
                        centerText: ratioBadge ?? "\(Int((min(1.0, fraction) * 100).rounded()))%",
                        tint: tint,
                        secondaryTint: secondaryTint,
                        size: 52,
                        lineWidth: 5.5
                    )
                }
                .frame(maxWidth: .infinity, minHeight: 74, alignment: .leading)
            } else {
                VStack(alignment: .leading, spacing: 7) {
                    HStack(spacing: 6) {
                        ColimaIconBadge(systemName: systemImage, tint: tint, size: 26)

                        Text(title)
                            .font(.caption2.weight(.bold))
                            .foregroundStyle(.secondary)
                            .textCase(.uppercase)
                            .tracking(0.5)
                            .lineLimit(1)

                        Spacer(minLength: 2)
                    }

                    HStack(alignment: .firstTextBaseline, spacing: 6) {
                        Text(value)
                            .font(.system(.title2, design: .rounded).weight(.bold).monospacedDigit())
                            .lineLimit(1)
                            .minimumScaleFactor(0.75)

                        Spacer(minLength: 2)

                        if let ratioBadge, !ratioBadge.isEmpty {
                            Text(ratioBadge)
                                .font(.caption2.weight(.semibold).monospacedDigit())
                                .foregroundStyle(tint)
                                .lineLimit(1)
                                .fixedSize(horizontal: true, vertical: false)
                                .padding(.horizontal, 6)
                                .padding(.vertical, 2)
                                .background(Capsule().fill(tint.opacity(0.15)))
                        }
                    }

                    if let subtitle, !subtitle.isEmpty {
                        Text(subtitle)
                            .font(.caption)
                            .foregroundStyle(.secondary)
                            .lineLimit(1)
                            .minimumScaleFactor(0.85)
                    }
                }
                .frame(maxWidth: .infinity, minHeight: 74, alignment: .leading)
            }
        }
    }
}

/// Interactive Bento quick-action tile used on Profile Overview and Launchpad sections.
struct ColimaQuickActionTile: View {
    let title: String
    let subtitle: String
    let systemImage: String
    var tint: Color = ColimaTheme.accent
    let action: () -> Void

    @Environment(\.isEnabled) private var isEnabled
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @State private var isHovered = false

    var body: some View {
        Button(action: action) {
            HStack(spacing: 10) {
                ColimaIconBadge(systemName: systemImage, tint: tint, size: 30)

                VStack(alignment: .leading, spacing: 2) {
                    Text(title)
                        .font(.subheadline.weight(.semibold))
                        .foregroundStyle(.primary)
                        .lineLimit(1)
                    Text(subtitle)
                        .font(.caption2)
                        .foregroundStyle(.secondary)
                        .lineLimit(1)
                }

                Spacer(minLength: 2)

                Image(systemName: "arrow.up.right")
                    .font(.caption2.weight(.semibold))
                    .foregroundStyle(isHovered && isEnabled ? tint : .secondary)
                    .accessibilityHidden(true)
            }
            .padding(10)
            .frame(maxWidth: .infinity, alignment: .leading)
            .background(
                RoundedRectangle(cornerRadius: 11, style: .continuous)
                    .fill(
                        LinearGradient(
                            colors: [
                                isHovered && isEnabled ? ColimaTheme.surfaceHover : ColimaTheme.surface,
                                ColimaTheme.surfaceBottom,
                            ],
                            startPoint: .top,
                            endPoint: .bottom
                        )
                    )
            )
            .overlay(
                RoundedRectangle(cornerRadius: 11, style: .continuous)
                    .strokeBorder(isHovered && isEnabled ? tint.opacity(0.45) : ColimaTheme.border, lineWidth: 1)
            )
            .contentShape(RoundedRectangle(cornerRadius: 11, style: .continuous))
        }
        .buttonStyle(.plain)
        .opacity(isEnabled ? 1.0 : 0.45)
        .animation(reduceMotion ? nil : .easeOut(duration: 0.13), value: isHovered)
        .onHover { isHovered = $0 }
    }
}

/// Tactile preset pill chip supporting optional full-width equal-grid stretching.
struct ColimaPresetChip: View {
    let title: String
    var subtitle: String? = nil
    var systemImage: String? = nil
    var isSelected: Bool = false
    var fillWidth: Bool = false
    let action: () -> Void

    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @State private var isHovered = false

    var body: some View {
        Button(action: action) {
            HStack(spacing: 7) {
                if let systemImage {
                    Image(systemName: systemImage)
                        .font(.caption.weight(.semibold))
                        .foregroundStyle(isSelected ? ColimaTheme.accent : .secondary)
                        .accessibilityHidden(true)
                }

                VStack(alignment: .leading, spacing: 2) {
                    Text(title)
                        .font(.caption.weight(.semibold))
                        .foregroundStyle(isSelected ? ColimaTheme.accent : .primary)
                        .lineLimit(1)
                    if let subtitle {
                        Text(subtitle)
                            .font(.caption2.monospacedDigit())
                            .foregroundStyle(.secondary)
                            .lineLimit(1)
                    }
                }
            }
            .frame(maxWidth: fillWidth ? .infinity : nil, alignment: .leading)
            .padding(.horizontal, 11)
            .padding(.vertical, 8)
            .background(
                RoundedRectangle(cornerRadius: 9, style: .continuous)
                    .fill(
                        isSelected
                            ? ColimaTheme.accent.opacity(0.16)
                            : (isHovered ? ColimaTheme.surfaceHover : ColimaTheme.surface)
                    )
            )
            .overlay(
                RoundedRectangle(cornerRadius: 9, style: .continuous)
                    .strokeBorder(
                        isSelected
                            ? ColimaTheme.accent.opacity(0.55)
                            : (isHovered ? ColimaTheme.borderStrong : ColimaTheme.border),
                        lineWidth: 1
                    )
            )
            .contentShape(RoundedRectangle(cornerRadius: 9, style: .continuous))
        }
        .buttonStyle(.plain)
        .animation(reduceMotion ? nil : .easeOut(duration: 0.12), value: isHovered)
        .onHover { isHovered = $0 }
    }
}

// MARK: - Custom Form & Table Controls

/// Recessed Sapphire-Glass text input replacing stock AppKit `.roundedBorder` boxes.
struct ColimaTextField: View {
    let placeholder: String
    @Binding var text: String
    var systemImage: String? = nil
    var monospaced: Bool = false
    var height: CGFloat = 32
    var onSubmitAction: (() -> Void)? = nil

    @FocusState private var isFocused: Bool

    var body: some View {
        HStack(spacing: 7) {
            if let systemImage {
                Image(systemName: systemImage)
                    .font(.caption.weight(.semibold))
                    .foregroundStyle(isFocused ? ColimaTheme.accent : .secondary)
                    .accessibilityHidden(true)
            }

            TextField(placeholder, text: $text)
                .textFieldStyle(.plain)
                .font(monospaced ? .system(.subheadline, design: .monospaced) : .subheadline)
                .autocorrectionDisabled()
                .focused($isFocused)
                .onSubmit {
                    onSubmitAction?()
                }
        }
        .padding(.horizontal, 10)
        .frame(height: height)
        .background(
            RoundedRectangle(cornerRadius: ColimaMetrics.controlRadius, style: .continuous)
                .fill(ColimaTheme.surfaceInset)
        )
        .overlay(
            RoundedRectangle(cornerRadius: ColimaMetrics.controlRadius, style: .continuous)
                .strokeBorder(isFocused ? ColimaTheme.accent.opacity(0.75) : ColimaTheme.border, lineWidth: 1)
        )
        .shadow(color: isFocused ? ColimaTheme.accent.opacity(0.18) : .clear, radius: 5, x: 0, y: 1)
    }
}

/// Custom pill segmented control with crisp focus border and optional icons.
struct ColimaSegmentedControl<Item: Hashable>: View {
    let items: [Item]
    @Binding var selection: Item
    let title: (Item) -> String
    var icon: ((Item) -> String?)? = nil

    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        HStack(spacing: 3) {
            ForEach(items, id: \.self) { item in
                let isSelected = selection == item
                Button {
                    withAnimation(reduceMotion ? nil : .easeOut(duration: 0.14)) {
                        selection = item
                    }
                } label: {
                    HStack(spacing: 5) {
                        if let iconName = icon?(item) {
                            Image(systemName: iconName)
                                .font(.caption2.weight(.semibold))
                                .foregroundStyle(isSelected ? ColimaTheme.accent : .secondary)
                                .accessibilityHidden(true)
                        }

                        Text(title(item))
                            .font(.caption.weight(isSelected ? .semibold : .medium))
                            .lineLimit(1)
                    }
                    .frame(maxWidth: .infinity)
                    .frame(height: 26)
                    .foregroundStyle(isSelected ? Color.primary : Color.secondary)
                    .background(
                        RoundedRectangle(cornerRadius: 6, style: .continuous)
                            .fill(isSelected ? ColimaTheme.surfaceElevated : Color.clear)
                    )
                    .overlay(
                        RoundedRectangle(cornerRadius: 6, style: .continuous)
                            .strokeBorder(isSelected ? ColimaTheme.accent.opacity(0.32) : Color.clear, lineWidth: 1)
                    )
                    .contentShape(RoundedRectangle(cornerRadius: 6, style: .continuous))
                }
                .buttonStyle(.plain)
            }
        }
        .padding(3)
        .background(
            RoundedRectangle(cornerRadius: 9, style: .continuous)
                .fill(ColimaTheme.surfaceInset)
        )
        .overlay(
            RoundedRectangle(cornerRadius: 9, style: .continuous)
                .strokeBorder(ColimaTheme.border, lineWidth: 1)
        )
    }
}

/// Custom resource stepper tile with +/- buttons, rounded numeral readout, and host allocation gauge.
struct ColimaStepperField: View {
    let title: String
    let unit: String
    @Binding var value: Int
    let range: ClosedRange<Int>
    var step: Int = 1
    var allocationFraction: Double? = nil
    var tint: Color = ColimaTheme.accent

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            Text(title)
                .font(.caption2.weight(.bold))
                .foregroundStyle(.secondary)
                .textCase(.uppercase)
                .tracking(0.5)

            HStack(spacing: 6) {
                ColimaIconButton(
                    systemName: "minus",
                    size: 26,
                    tint: .primary,
                    filled: true,
                    accessibilityLabel: "Decrease \(title)"
                ) {
                    value = max(range.lowerBound, value - step)
                }
                .disabled(value <= range.lowerBound)

                Spacer(minLength: 4)

                HStack(alignment: .firstTextBaseline, spacing: 3) {
                    Text("\(value)")
                        .font(.system(.title3, design: .rounded).weight(.bold).monospacedDigit())
                    Text(unit)
                        .font(.caption.weight(.medium))
                        .foregroundStyle(.secondary)
                }

                Spacer(minLength: 4)

                ColimaIconButton(
                    systemName: "plus",
                    size: 26,
                    tint: tint,
                    filled: true,
                    accessibilityLabel: "Increase \(title)"
                ) {
                    value = min(range.upperBound, value + step)
                }
                .disabled(value >= range.upperBound)
            }

            if let allocationFraction {
                let clamped = min(1.0, max(0.05, allocationFraction))
                GeometryReader { geo in
                    ZStack(alignment: .leading) {
                        Capsule()
                            .fill(ColimaTheme.surface)
                        Capsule()
                            .fill(
                                LinearGradient(
                                    colors: [tint, ColimaTheme.accentCyan],
                                    startPoint: .leading,
                                    endPoint: .trailing
                                )
                            )
                            .frame(width: max(6, geo.size.width * clamped))
                    }
                }
                .frame(height: 5)
            } else {
                Capsule()
                    .fill(tint.opacity(0.28))
                    .frame(height: 5)
            }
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
}

/// Crisp custom 18x18 rounded-square checkbox with cobalt gradient fill when checked.
struct ColimaCheckbox: View {
    let isChecked: Bool
    let accessibilityLabel: String
    let action: () -> Void

    var body: some View {
        Button(action: action) {
            ZStack {
                RoundedRectangle(cornerRadius: 5, style: .continuous)
                    .fill(
                        isChecked
                            ? LinearGradient(
                                colors: [ColimaTheme.accent, ColimaTheme.accentCyan.opacity(0.9)],
                                startPoint: .topLeading,
                                endPoint: .bottomTrailing
                            )
                            : LinearGradient(
                                colors: [ColimaTheme.surfaceInset, ColimaTheme.surfaceInset],
                                startPoint: .topLeading,
                                endPoint: .bottomTrailing
                            )
                    )
                RoundedRectangle(cornerRadius: 5, style: .continuous)
                    .strokeBorder(isChecked ? Color.white.opacity(0.24) : ColimaTheme.borderStrong, lineWidth: 1)

                if isChecked {
                    Image(systemName: "checkmark")
                        .font(.system(size: 10, weight: .bold))
                        .foregroundStyle(Color.white)
                }
            }
            .frame(width: 18, height: 18)
            .frame(width: 24, height: 24)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityLabel(accessibilityLabel)
        .accessibilityAddTraits(isChecked ? .isSelected : [])
    }
}

// MARK: - Ambient Workspace Header

/// Shared obsidian-glass hero header for Profile, Containers, and Images workspaces.
struct ColimaWorkspaceHeader<Badges: View, Actions: View, BottomBar: View>: View {
    let title: String
    var subtitle: String? = nil
    let systemImage: String
    var tint: Color = ColimaTheme.accent
    var glowColor: Color = ColimaTheme.heroGlowIdle
    @ViewBuilder var badges: () -> Badges
    @ViewBuilder var actions: () -> Actions
    @ViewBuilder var bottomBar: () -> BottomBar

    init(
        title: String,
        subtitle: String? = nil,
        systemImage: String,
        tint: Color = ColimaTheme.accent,
        glowColor: Color = ColimaTheme.heroGlowIdle,
        @ViewBuilder badges: @escaping () -> Badges = { EmptyView() },
        @ViewBuilder actions: @escaping () -> Actions = { EmptyView() },
        @ViewBuilder bottomBar: @escaping () -> BottomBar = { EmptyView() }
    ) {
        self.title = title
        self.subtitle = subtitle
        self.systemImage = systemImage
        self.tint = tint
        self.glowColor = glowColor
        self.badges = badges
        self.actions = actions
        self.bottomBar = bottomBar
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 14) {
            HStack(alignment: .center, spacing: 14) {
                ColimaIconBadge(systemName: systemImage, tint: tint, size: 44, glow: true)

                VStack(alignment: .leading, spacing: 6) {
                    HStack(spacing: 10) {
                        Text(title)
                            .font(.system(size: 22, weight: .bold, design: .rounded))
                            .lineLimit(1)

                        badges()
                    }

                    if let subtitle, !subtitle.isEmpty {
                        Text(subtitle)
                            .font(.caption)
                            .foregroundStyle(.secondary)
                            .lineLimit(1)
                    }
                }

                Spacer(minLength: 8)

                actions()
            }

            bottomBar()
        }
        .padding(.horizontal, 22)
        .padding(.top, 18)
        .padding(.bottom, 14)
        .background(
            ZStack(alignment: .topLeading) {
                ColimaTheme.surface
                RadialGradient(
                    colors: [glowColor, .clear],
                    center: .topLeading,
                    startRadius: 12,
                    endRadius: 380
                )
            }
        )
    }
}

// MARK: - Section Header

struct ColimaSectionHeader<Trailing: View>: View {
    let title: String
    var systemImage: String?
    @ViewBuilder var trailing: () -> Trailing

    init(
        _ title: String,
        systemImage: String? = nil,
        @ViewBuilder trailing: @escaping () -> Trailing = { EmptyView() }
    ) {
        self.title = title
        self.systemImage = systemImage
        self.trailing = trailing
    }

    var body: some View {
        HStack(spacing: 8) {
            if let systemImage {
                Image(systemName: systemImage)
                    .font(.subheadline.weight(.semibold))
                    .foregroundStyle(ColimaTheme.accent)
                    .accessibilityHidden(true)
            }

            Text(title)
                .font(.subheadline.weight(.semibold))
                .foregroundStyle(.primary)

            Spacer()

            trailing()
        }
    }
}

// MARK: - Pill Tab Bar

/// Descriptor for items rendered in `ColimaTabBar`.
protocol ColimaTabItem: Hashable, Identifiable {
    var title: String { get }
    var systemImage: String { get }
}

/// Crisp left-aligned pill tab switcher replacing stretched full-width segmented pickers.
struct ColimaTabBar<Tab: ColimaTabItem>: View {
    let tabs: [Tab]
    @Binding var selection: Tab
    var liveIndicatorTab: Tab? = nil
    var badgeText: ((Tab) -> String?)? = nil

    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        HStack(spacing: 4) {
            ForEach(tabs) { tab in
                let isSelected = selection == tab
                Button {
                    withAnimation(reduceMotion ? nil : .easeOut(duration: 0.16)) {
                        selection = tab
                    }
                } label: {
                    HStack(spacing: 6) {
                        Image(systemName: tab.systemImage)
                            .font(.caption.weight(.semibold))
                            .foregroundStyle(isSelected ? ColimaTheme.accent : .secondary)
                            .accessibilityHidden(true)

                        Text(tab.title)
                            .font(.subheadline.weight(isSelected ? .semibold : .medium))

                        if liveIndicatorTab == tab {
                            Circle()
                                .fill(ColimaTheme.runningDot)
                                .frame(width: 6, height: 6)
                                .accessibilityHidden(true)
                        } else if let badge = badgeText?(tab), !badge.isEmpty {
                            Text(badge)
                                .font(.caption2.weight(.semibold).monospacedDigit())
                                .foregroundStyle(.secondary)
                                .padding(.horizontal, 5)
                                .padding(.vertical, 1)
                                .background(Capsule().fill(ColimaTheme.surfaceInset))
                        }
                    }
                    .padding(.horizontal, 12)
                    .padding(.vertical, 6)
                    .frame(minHeight: 30)
                    .foregroundStyle(isSelected ? Color.primary : Color.secondary)
                    .background(
                        RoundedRectangle(cornerRadius: 7, style: .continuous)
                            .fill(isSelected ? ColimaTheme.surfaceElevated : Color.clear)
                    )
                    .overlay(
                        RoundedRectangle(cornerRadius: 7, style: .continuous)
                            .strokeBorder(isSelected ? ColimaTheme.borderStrong : Color.clear, lineWidth: 1)
                    )
                    .contentShape(RoundedRectangle(cornerRadius: 7, style: .continuous))
                }
                .buttonStyle(.plain)
                .accessibilityAddTraits(isSelected ? .isSelected : [])
            }
        }
        .padding(3)
        .background(
            RoundedRectangle(cornerRadius: 10, style: .continuous)
                .fill(ColimaTheme.surfaceInset)
        )
        .overlay(
            RoundedRectangle(cornerRadius: 10, style: .continuous)
                .strokeBorder(ColimaTheme.border, lineWidth: 1)
        )
    }
}

// MARK: - Search Field

/// Consistent search field with hairline border, icon, focus ring, and accessible clear button.
struct ColimaSearchField: View {
    let placeholder: String
    @Binding var text: String
    let clearAccessibilityLabel: String

    @FocusState private var isFocused: Bool

    var body: some View {
        HStack(spacing: 7) {
            Image(systemName: "magnifyingglass")
                .font(.caption.weight(.semibold))
                .foregroundStyle(isFocused ? ColimaTheme.accent : .secondary)
                .accessibilityHidden(true)

            TextField(placeholder, text: $text)
                .textFieldStyle(.plain)
                .font(.subheadline)
                .focused($isFocused)

            if !text.isEmpty {
                Button {
                    text = ""
                } label: {
                    Image(systemName: "xmark.circle.fill")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                        .frame(width: 22, height: 22)
                }
                .buttonStyle(.plain)
                .accessibilityLabel(clearAccessibilityLabel)
            }
        }
        .padding(.horizontal, 10)
        .frame(height: 30)
        .background(
            RoundedRectangle(cornerRadius: ColimaMetrics.controlRadius, style: .continuous)
                .fill(ColimaTheme.surfaceInset)
        )
        .overlay(
            RoundedRectangle(cornerRadius: ColimaMetrics.controlRadius, style: .continuous)
                .strokeBorder(isFocused ? ColimaTheme.accent.opacity(0.70) : ColimaTheme.border, lineWidth: 1)
        )
    }
}

// MARK: - Copy Button

/// Copies text to NSPasteboard and briefly shows a checkmark confirmation.
struct ColimaCopyButton: View {
    let textToCopy: String
    let accessibilityLabel: String
    var title: String? = nil
    var onDarkSurface: Bool = false
    var compact: Bool = true

    @Environment(\.isEnabled) private var isEnabled
    @State private var copied = false
    @State private var isHovered = false

    var body: some View {
        Button {
            NSPasteboard.general.clearContents()
            NSPasteboard.general.setString(textToCopy, forType: .string)
            copied = true
            Task { @MainActor in
                try? await Task.sleep(for: .seconds(1.5))
                copied = false
            }
        } label: {
            Group {
                if let title {
                    Label(copied ? "Copied" : title, systemImage: copied ? "checkmark" : "doc.on.doc")
                        .font(.caption.weight(.medium))
                        .padding(.horizontal, 10)
                        .frame(height: compact ? 28 : 32)
                } else {
                    Image(systemName: copied ? "checkmark" : "doc.on.doc")
                        .font(.system(size: 12, weight: .medium))
                        .frame(width: 28, height: 28)
                }
            }
            .foregroundStyle(foregroundColor)
            .background(
                RoundedRectangle(cornerRadius: 7, style: .continuous)
                    .fill(backgroundColor)
            )
            .overlay(
                RoundedRectangle(cornerRadius: 7, style: .continuous)
                    .strokeBorder(borderColor, lineWidth: 1)
            )
            .contentShape(RoundedRectangle(cornerRadius: 7, style: .continuous))
        }
        .buttonStyle(.plain)
        .opacity(isEnabled ? 1.0 : 0.45)
        .accessibilityLabel(accessibilityLabel)
        .onHover { isHovered = $0 }
    }

    private var foregroundColor: Color {
        if copied {
            return onDarkSurface ? ColimaTheme.runningDot : ColimaTheme.runningText
        }
        return onDarkSurface ? Color.white.opacity(0.88) : .primary
    }

    private var backgroundColor: Color {
        if onDarkSurface {
            return isHovered && isEnabled ? Color.white.opacity(0.14) : Color.white.opacity(0.08)
        }
        return isHovered && isEnabled ? ColimaTheme.surfaceHover : (title != nil ? ColimaTheme.surfaceElevated : Color.clear)
    }

    private var borderColor: Color {
        if onDarkSurface {
            return Color.white.opacity(0.14)
        }
        if title != nil {
            return isHovered && isEnabled ? ColimaTheme.borderStrong : ColimaTheme.border
        }
        return isHovered && isEnabled ? ColimaTheme.border : Color.clear
    }
}

// MARK: - Console Header, Line & Syntax-Highlighted Command Preview

/// Polished dark terminal header strip with muted macOS-style dots and live status.
struct ColimaTerminalHeader<Trailing: View>: View {
    let title: String
    var isStreaming: Bool = false
    @ViewBuilder var trailing: () -> Trailing

    init(
        title: String,
        isStreaming: Bool = false,
        @ViewBuilder trailing: @escaping () -> Trailing = { EmptyView() }
    ) {
        self.title = title
        self.isStreaming = isStreaming
        self.trailing = trailing
    }

    var body: some View {
        HStack(spacing: 10) {
            HStack(spacing: 6) {
                Circle().fill(Color(red: 0xFF / 255.0, green: 0x5F / 255.0, blue: 0x56 / 255.0).opacity(0.85)).frame(width: 9, height: 9)
                Circle().fill(Color(red: 0xFF / 255.0, green: 0xBD / 255.0, blue: 0x2E / 255.0).opacity(0.85)).frame(width: 9, height: 9)
                Circle().fill(Color(red: 0x27 / 255.0, green: 0xC9 / 255.0, blue: 0x3F / 255.0).opacity(0.85)).frame(width: 9, height: 9)
            }
            .accessibilityHidden(true)

            Text(title)
                .font(.system(.caption, design: .monospaced).weight(.medium))
                .foregroundStyle(Color.white.opacity(0.75))
                .lineLimit(1)
                .truncationMode(.middle)

            if isStreaming {
                HStack(spacing: 5) {
                    ProgressView()
                        .controlSize(.small)
                        .colorScheme(.dark)
                    Text("LIVE")
                        .font(.system(size: 10, weight: .bold, design: .monospaced))
                        .foregroundStyle(ColimaTheme.runningDot)
                }
                .padding(.horizontal, 6)
                .padding(.vertical, 2)
                .background(Capsule().fill(ColimaTheme.runningDot.opacity(0.18)))
            }

            Spacer()

            trailing()
        }
        .padding(.horizontal, 12)
        .padding(.vertical, 8)
        .background(ColimaTheme.consoleHeader)
    }
}

/// Renders a single console line with semantic level tinting.
struct ColimaConsoleLineText: View {
    let line: String
    var font: Font = .system(.caption, design: .monospaced)

    var body: some View {
        Text(line)
            .font(font)
            .foregroundStyle(lineColor)
            .textSelection(.enabled)
            .frame(maxWidth: .infinity, alignment: .leading)
    }

    private var lineColor: Color {
        let upper = line.uppercased()
        if upper.contains("ERROR") || upper.contains("FATAL") || upper.contains("ERR!") || upper.contains("FAIL") {
            return ColimaTheme.consoleErrorText
        }
        if upper.contains("WARN") {
            return ColimaTheme.consoleWarnText
        }
        if upper.contains("INFO") || upper.hasPrefix("$ ") || upper.contains("==>") {
            return ColimaTheme.consoleInfoText
        }
        return ColimaTheme.consoleBodyText
    }
}

/// Reusable obsidian command-preview terminal block with syntax-tinted CLI tokens and copy button.
struct ColimaCommandPreviewBox: View {
    let command: String
    var copyAccessibilityLabel: String = "Copy command preview"

    var body: some View {
        HStack(alignment: .center, spacing: 10) {
            Text("$")
                .font(.system(.callout, design: .monospaced).weight(.bold))
                .foregroundStyle(ColimaTheme.runningDot)
                .accessibilityHidden(true)

            Text(highlightedCommand)
                .font(.system(.callout, design: .monospaced))
                .lineLimit(2)
                .textSelection(.enabled)
                .frame(maxWidth: .infinity, alignment: .leading)

            ColimaCopyButton(
                textToCopy: command,
                accessibilityLabel: copyAccessibilityLabel,
                onDarkSurface: true
            )
        }
        .padding(.horizontal, 12)
        .padding(.vertical, 9)
        .background(
            RoundedRectangle(cornerRadius: 10, style: .continuous)
                .fill(ColimaTheme.consoleBackground)
        )
        .overlay(
            RoundedRectangle(cornerRadius: 10, style: .continuous)
                .strokeBorder(ColimaTheme.consoleBorder, lineWidth: 1)
        )
    }

    private var highlightedCommand: AttributedString {
        let tokens = command.split(separator: " ", omittingEmptySubsequences: true)
        var result = AttributedString()

        for (index, rawToken) in tokens.enumerated() {
            if index > 0 {
                result.append(AttributedString(" "))
            }
            let token = String(rawToken)
            var part = AttributedString(token)
            if index == 0 {
                part.foregroundColor = ColimaTheme.syntaxCommand
                part.inlinePresentationIntent = .stronglyEmphasized
            } else if index == 1 {
                part.foregroundColor = ColimaTheme.syntaxSubcommand
                part.inlinePresentationIntent = .stronglyEmphasized
            } else if token.hasPrefix("-") {
                part.foregroundColor = ColimaTheme.syntaxFlag
            } else {
                part.foregroundColor = ColimaTheme.syntaxValue
            }
            result.append(part)
        }

        return result
    }
}

// MARK: - Empty State

/// Centered empty state with glowing squircle badge and constrained copy width.
struct ColimaEmptyStateView<Action: View>: View {
    let title: String
    let message: String
    let systemImage: String
    var tint: Color = ColimaTheme.accent
    @ViewBuilder var action: () -> Action

    init(
        title: String,
        message: String,
        systemImage: String,
        tint: Color = ColimaTheme.accent,
        @ViewBuilder action: @escaping () -> Action = { EmptyView() }
    ) {
        self.title = title
        self.message = message
        self.systemImage = systemImage
        self.tint = tint
        self.action = action
    }

    var body: some View {
        VStack(spacing: 16) {
            ColimaIconBadge(systemName: systemImage, tint: tint, size: 54, glow: true)

            VStack(spacing: 6) {
                Text(title)
                    .font(.system(.title3, design: .rounded).weight(.bold))
                    .multilineTextAlignment(.center)

                Text(message)
                    .font(.subheadline)
                    .foregroundStyle(.secondary)
                    .multilineTextAlignment(.center)
                    .frame(maxWidth: 380)
            }

            action()
        }
        .padding(32)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }
}

// MARK: - Notice Banner

/// Unified status/error/prune notice banner with copy and dismiss actions.
struct ColimaNoticeBanner: View {
    enum Kind {
        case error
        case info
        case success
    }

    let kind: Kind
    let message: String
    var showCopy: Bool = false
    var copyAccessibilityLabel: String = "Copy message"
    var onDismiss: (() -> Void)? = nil
    var dismissAccessibilityLabel: String = "Dismiss notice"

    private var tint: Color {
        switch kind {
        case .error: ColimaTheme.destructive
        case .info: ColimaTheme.accent
        case .success: ColimaTheme.runningDot
        }
    }

    private var fill: Color {
        switch kind {
        case .error: ColimaTheme.destructiveFill
        case .info: ColimaTheme.accent.opacity(0.11)
        case .success: ColimaTheme.runningFill
        }
    }

    private var iconName: String {
        switch kind {
        case .error: "exclamationmark.triangle.fill"
        case .info: "info.circle.fill"
        case .success: "checkmark.circle.fill"
        }
    }

    var body: some View {
        HStack(alignment: .center, spacing: 10) {
            Image(systemName: iconName)
                .font(.subheadline)
                .foregroundStyle(tint)
                .accessibilityHidden(true)

            Text(message)
                .font(.caption)
                .foregroundStyle(.primary)
                .textSelection(.enabled)
                .frame(maxWidth: .infinity, alignment: .leading)

            if showCopy {
                ColimaCopyButton(
                    textToCopy: message,
                    accessibilityLabel: copyAccessibilityLabel
                )
            }

            if let onDismiss {
                ColimaIconButton(
                    systemName: "xmark",
                    size: 26,
                    tint: .secondary,
                    filled: false,
                    accessibilityLabel: dismissAccessibilityLabel,
                    action: onDismiss
                )
            }
        }
        .padding(.horizontal, 12)
        .padding(.vertical, 8)
        .background(
            RoundedRectangle(cornerRadius: ColimaMetrics.controlRadius, style: .continuous)
                .fill(fill)
        )
        .overlay(
            RoundedRectangle(cornerRadius: ColimaMetrics.controlRadius, style: .continuous)
                .strokeBorder(tint.opacity(0.28), lineWidth: 1)
        )
    }
}

// MARK: - Micro-Pill Chip

struct ColimaMetaChip: View {
    let text: String
    var systemImage: String? = nil
    var monospaced: Bool = false
    var tint: Color? = nil

    var body: some View {
        HStack(spacing: 4) {
            if let systemImage {
                Image(systemName: systemImage)
                    .font(.system(size: 9.5, weight: .semibold))
                    .foregroundStyle(tint ?? .secondary)
                    .accessibilityHidden(true)
            }

            Text(text)
                .font(monospaced ? .system(.caption2, design: .monospaced).weight(.medium) : .caption2.weight(.medium))
                .foregroundStyle(tint ?? .secondary)
                .lineLimit(1)
        }
        .fixedSize(horizontal: true, vertical: false)
        .padding(.horizontal, 7)
        .padding(.vertical, 3)
        .background(
            RoundedRectangle(cornerRadius: 6, style: .continuous)
                .fill(tint?.opacity(0.12) ?? ColimaTheme.surfaceInset)
        )
        .overlay(
            RoundedRectangle(cornerRadius: 6, style: .continuous)
                .strokeBorder(tint?.opacity(0.24) ?? ColimaTheme.border, lineWidth: 1)
        )
    }
}

// MARK: - Hover Row Modifier

private struct ColimaHoverRowModifier: ViewModifier {
    let isSelected: Bool
    @State private var isHovered = false
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    func body(content: Content) -> some View {
        content
            .background(backgroundColor)
            .animation(reduceMotion ? nil : .easeOut(duration: 0.12), value: isHovered)
            .onHover { hovering in
                isHovered = hovering
            }
    }

    private var backgroundColor: Color {
        if isSelected {
            return ColimaTheme.accent.opacity(0.13)
        }
        if isHovered {
            return ColimaTheme.surfaceHover
        }
        return Color.clear
    }
}

extension View {
    func colimaHoverRow(isSelected: Bool = false) -> some View {
        modifier(ColimaHoverRowModifier(isSelected: isSelected))
    }
}
