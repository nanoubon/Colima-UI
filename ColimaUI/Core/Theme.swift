import AppKit
import SwiftUI

/// Centralized adaptive Light/Dark design tokens for Colima UI ("Sapphire Glass & Precision Bento").
enum ColimaTheme {
    // MARK: - Brand & Accents

    static let accent = dynamic(
        light: NSColor(srgbRed: 0x1D / 255.0, green: 0x64 / 255.0, blue: 0xF2 / 255.0, alpha: 1),
        dark: NSColor(srgbRed: 0x4D / 255.0, green: 0x9B / 255.0, blue: 0xFF / 255.0, alpha: 1)
    )

    static let accentCyan = dynamic(
        light: NSColor(srgbRed: 0x02 / 255.0, green: 0x84 / 255.0, blue: 0xC7 / 255.0, alpha: 1),
        dark: NSColor(srgbRed: 0x22 / 255.0, green: 0xD3 / 255.0, blue: 0xEE / 255.0, alpha: 1)
    )

    static let sidebarSelectedFill = dynamic(
        light: NSColor(srgbRed: 0x1D / 255.0, green: 0x64 / 255.0, blue: 0xF2 / 255.0, alpha: 0.12),
        dark: NSColor(srgbRed: 0x4D / 255.0, green: 0x9B / 255.0, blue: 0xFF / 255.0, alpha: 0.18)
    )

    static let memoryTint = dynamic(
        light: NSColor(srgbRed: 0x7C / 255.0, green: 0x3A / 255.0, blue: 0xED / 255.0, alpha: 1),
        dark: NSColor(srgbRed: 0xA7 / 255.0, green: 0x8B / 255.0, blue: 0xFA / 255.0, alpha: 1)
    )

    static let diskTint = dynamic(
        light: NSColor(srgbRed: 0x0D / 255.0, green: 0x94 / 255.0, blue: 0x88 / 255.0, alpha: 1),
        dark: NSColor(srgbRed: 0x2D / 255.0, green: 0xD4 / 255.0, blue: 0xBF / 255.0, alpha: 1)
    )

    // MARK: - Atmospheric Hero Glows

    static let heroGlowRunning = dynamic(
        light: NSColor(srgbRed: 0x10 / 255.0, green: 0xB9 / 255.0, blue: 0x81 / 255.0, alpha: 0.12),
        dark: NSColor(srgbRed: 0x10 / 255.0, green: 0xB9 / 255.0, blue: 0x81 / 255.0, alpha: 0.19)
    )

    static let heroGlowIdle = dynamic(
        light: NSColor(srgbRed: 0x1D / 255.0, green: 0x64 / 255.0, blue: 0xF2 / 255.0, alpha: 0.10),
        dark: NSColor(srgbRed: 0x4D / 255.0, green: 0x9B / 255.0, blue: 0xFF / 255.0, alpha: 0.16)
    )

    static let heroGlowBroken = dynamic(
        light: NSColor(srgbRed: 0xC8 / 255.0, green: 0x28 / 255.0, blue: 0x1E / 255.0, alpha: 0.10),
        dark: NSColor(srgbRed: 0xF8 / 255.0, green: 0x71 / 255.0, blue: 0x71 / 255.0, alpha: 0.17)
    )

    // MARK: - Layered Architectural Surfaces & Hairlines

    static let shellBackground = dynamic(
        light: NSColor(srgbRed: 0xE4 / 255.0, green: 0xEA / 255.0, blue: 0xF4 / 255.0, alpha: 1),
        dark: NSColor(srgbRed: 0x08 / 255.0, green: 0x0C / 255.0, blue: 0x14 / 255.0, alpha: 1)
    )

    static let canvasBackground = dynamic(
        light: NSColor(srgbRed: 0xF4 / 255.0, green: 0xF7 / 255.0, blue: 0xFC / 255.0, alpha: 1),
        dark: NSColor(srgbRed: 0x0D / 255.0, green: 0x12 / 255.0, blue: 0x1F / 255.0, alpha: 1)
    )

    static let surface = dynamic(
        light: NSColor(srgbRed: 0xFF / 255.0, green: 0xFF / 255.0, blue: 0xFF / 255.0, alpha: 1),
        dark: NSColor(srgbRed: 0x14 / 255.0, green: 0x1C / 255.0, blue: 0x2E / 255.0, alpha: 1)
    )

    static let surfaceBottom = dynamic(
        light: NSColor(srgbRed: 0xFA / 255.0, green: 0xFB / 255.0, blue: 0xFD / 255.0, alpha: 1),
        dark: NSColor(srgbRed: 0x10 / 255.0, green: 0x17 / 255.0, blue: 0x26 / 255.0, alpha: 1)
    )

    static let surfaceElevated = dynamic(
        light: NSColor(srgbRed: 0xFF / 255.0, green: 0xFF / 255.0, blue: 0xFF / 255.0, alpha: 1),
        dark: NSColor(srgbRed: 0x1B / 255.0, green: 0x25 / 255.0, blue: 0x3D / 255.0, alpha: 1)
    )

    static let surfaceHover = dynamic(
        light: NSColor(srgbRed: 0xEB / 255.0, green: 0xF1 / 255.0, blue: 0xFA / 255.0, alpha: 1),
        dark: NSColor(srgbRed: 0x21 / 255.0, green: 0x2D / 255.0, blue: 0x4A / 255.0, alpha: 1)
    )

    static let surfaceInset = dynamic(
        light: NSColor(srgbRed: 0xE7 / 255.0, green: 0xEE / 255.0, blue: 0xF8 / 255.0, alpha: 1),
        dark: NSColor(srgbRed: 0x09 / 255.0, green: 0x0D / 255.0, blue: 0x17 / 255.0, alpha: 1)
    )

    static let sidebarTintOverlay = dynamic(
        light: NSColor(srgbRed: 0xE4 / 255.0, green: 0xEA / 255.0, blue: 0xF4 / 255.0, alpha: 0.72),
        dark: NSColor(srgbRed: 0x08 / 255.0, green: 0x0C / 255.0, blue: 0x14 / 255.0, alpha: 0.74)
    )

    static let border = dynamic(
        light: NSColor(srgbRed: 0x0F / 255.0, green: 0x17 / 255.0, blue: 0x2A / 255.0, alpha: 0.09),
        dark: NSColor(srgbRed: 1, green: 1, blue: 1, alpha: 0.08)
    )

    static let borderStrong = dynamic(
        light: NSColor(srgbRed: 0x0F / 255.0, green: 0x17 / 255.0, blue: 0x2A / 255.0, alpha: 0.16),
        dark: NSColor(srgbRed: 1, green: 1, blue: 1, alpha: 0.16)
    )

    static let specularTop = dynamic(
        light: NSColor(srgbRed: 1, green: 1, blue: 1, alpha: 0.95),
        dark: NSColor(srgbRed: 1, green: 1, blue: 1, alpha: 0.17)
    )

    // MARK: - Semantic Status Tokens

    static let runningDot = dynamic(
        light: NSColor(srgbRed: 0x10 / 255.0, green: 0xB9 / 255.0, blue: 0x81 / 255.0, alpha: 1),
        dark: NSColor(srgbRed: 0x34 / 255.0, green: 0xD3 / 255.0, blue: 0x99 / 255.0, alpha: 1)
    )

    static let runningText = dynamic(
        light: NSColor(srgbRed: 0x04 / 255.0, green: 0x78 / 255.0, blue: 0x57 / 255.0, alpha: 1),
        dark: NSColor(srgbRed: 0x6E / 255.0, green: 0xE7 / 255.0, blue: 0xB7 / 255.0, alpha: 1)
    )

    static let runningFill = dynamic(
        light: NSColor(srgbRed: 0x10 / 255.0, green: 0xB9 / 255.0, blue: 0x81 / 255.0, alpha: 0.14),
        dark: NSColor(srgbRed: 0x10 / 255.0, green: 0xB9 / 255.0, blue: 0x81 / 255.0, alpha: 0.17)
    )

    static let stoppedDot = dynamic(
        light: NSColor(srgbRed: 0x64 / 255.0, green: 0x74 / 255.0, blue: 0x8B / 255.0, alpha: 1),
        dark: NSColor(srgbRed: 0x94 / 255.0, green: 0xA3 / 255.0, blue: 0xB8 / 255.0, alpha: 1)
    )

    static let stoppedText = dynamic(
        light: NSColor(srgbRed: 0x47 / 255.0, green: 0x55 / 255.0, blue: 0x69 / 255.0, alpha: 1),
        dark: NSColor(srgbRed: 0xCB / 255.0, green: 0xD5 / 255.0, blue: 0xE1 / 255.0, alpha: 1)
    )

    static let stoppedFill = dynamic(
        light: NSColor(srgbRed: 0x64 / 255.0, green: 0x74 / 255.0, blue: 0x8B / 255.0, alpha: 0.13),
        dark: NSColor(srgbRed: 0x94 / 255.0, green: 0xA3 / 255.0, blue: 0xB8 / 255.0, alpha: 0.14)
    )

    static let warningDot = dynamic(
        light: NSColor(srgbRed: 0xD9 / 255.0, green: 0x77 / 255.0, blue: 0x06 / 255.0, alpha: 1),
        dark: NSColor(srgbRed: 0xFB / 255.0, green: 0xBF / 255.0, blue: 0x24 / 255.0, alpha: 1)
    )

    static let warningText = dynamic(
        light: NSColor(srgbRed: 0xB4 / 255.0, green: 0x53 / 255.0, blue: 0x09 / 255.0, alpha: 1),
        dark: NSColor(srgbRed: 0xFD / 255.0, green: 0xE6 / 255.0, blue: 0x8A / 255.0, alpha: 1)
    )

    static let warningFill = dynamic(
        light: NSColor(srgbRed: 0xD9 / 255.0, green: 0x77 / 255.0, blue: 0x06 / 255.0, alpha: 0.14),
        dark: NSColor(srgbRed: 0xFB / 255.0, green: 0xBF / 255.0, blue: 0x24 / 255.0, alpha: 0.17)
    )

    static let destructive = dynamic(
        light: NSColor(srgbRed: 0xC8 / 255.0, green: 0x28 / 255.0, blue: 0x1E / 255.0, alpha: 1),
        dark: NSColor(srgbRed: 0xFB / 255.0, green: 0x71 / 255.0, blue: 0x85 / 255.0, alpha: 1)
    )

    static let destructiveButton = dynamic(
        light: NSColor(srgbRed: 0xC8 / 255.0, green: 0x28 / 255.0, blue: 0x1E / 255.0, alpha: 1),
        dark: NSColor(srgbRed: 0xE1 / 255.0, green: 0x1D / 255.0, blue: 0x48 / 255.0, alpha: 1)
    )

    static let destructiveFill = dynamic(
        light: NSColor(srgbRed: 0xC8 / 255.0, green: 0x28 / 255.0, blue: 0x1E / 255.0, alpha: 0.10),
        dark: NSColor(srgbRed: 0xFB / 255.0, green: 0x71 / 255.0, blue: 0x85 / 255.0, alpha: 0.16)
    )

    // MARK: - Obsidian Console & CLI Syntax Highlighting Tokens

    static let consoleBackground = Color(red: 0x0A / 255.0, green: 0x0E / 255.0, blue: 0x17 / 255.0)
    static let consoleHeader = Color(red: 0x12 / 255.0, green: 0x18 / 255.0, blue: 0x26 / 255.0)
    static let consoleBorder = Color.white.opacity(0.09)
    static let consoleErrorText = Color(red: 0xFB / 255.0, green: 0x71 / 255.0, blue: 0x85 / 255.0)
    static let consoleWarnText = Color(red: 0xFB / 255.0, green: 0xBF / 255.0, blue: 0x24 / 255.0)
    static let consoleInfoText = Color(red: 0x60 / 255.0, green: 0xA5 / 255.0, blue: 0xFA / 255.0)
    static let consoleBodyText = Color(red: 0xE2 / 255.0, green: 0xE8 / 255.0, blue: 0xF0 / 255.0)

    static let syntaxCommand = Color.white
    static let syntaxSubcommand = Color(red: 0x60 / 255.0, green: 0xA5 / 255.0, blue: 0xFA / 255.0)
    static let syntaxFlag = Color(red: 0x2D / 255.0, green: 0xD4 / 255.0, blue: 0xBF / 255.0)
    static let syntaxValue = Color(red: 0xFD / 255.0, green: 0xBA / 255.0, blue: 0x74 / 255.0)

    // MARK: - Dynamic Helper

    private static func dynamic(light: NSColor, dark: NSColor) -> Color {
        Color(nsColor: NSColor(name: nil) { appearance in
            let match = appearance.bestMatch(from: [.darkAqua, .aqua])
            return match == .darkAqua ? dark : light
        })
    }
}

/// Shared spacing and corner radius constants aligned to a 4/8pt grid.
enum ColimaMetrics {
    static let cardRadius: CGFloat = 14
    static let controlRadius: CGFloat = 8
    static let pillRadius: CGFloat = 6

    static let xs: CGFloat = 4
    static let sm: CGFloat = 8
    static let md: CGFloat = 12
    static let lg: CGFloat = 16
    static let xl: CGFloat = 20
    static let xxl: CGFloat = 24
}

// MARK: - Native macOS Vibrancy & Titlebar Chrome

/// Wraps `NSVisualEffectView` for genuine native macOS sidebar vibrancy.
struct VisualEffectBackground: NSViewRepresentable {
    var material: NSVisualEffectView.Material = .sidebar
    var blendingMode: NSVisualEffectView.BlendingMode = .behindWindow

    func makeNSView(context: Context) -> NSVisualEffectView {
        let view = NSVisualEffectView()
        view.material = material
        view.blendingMode = blendingMode
        view.state = .followsWindowActiveState
        return view
    }

    func updateNSView(_ nsView: NSVisualEffectView, context: Context) {
        nsView.material = material
        nsView.blendingMode = blendingMode
    }
}

/// Configures full-bleed transparent titlebar and shell window backing on the hosting `NSWindow`.
struct WindowChromeModifier: NSViewRepresentable {
    func makeNSView(context: Context) -> NSView {
        let view = NSView()
        DispatchQueue.main.async {
            applyChrome(to: view.window)
        }
        return view
    }

    func updateNSView(_ nsView: NSView, context: Context) {
        DispatchQueue.main.async {
            applyChrome(to: nsView.window)
        }
    }

    private func applyChrome(to window: NSWindow?) {
        guard let window else { return }
        window.titlebarAppearsTransparent = true
        window.titleVisibility = .hidden
        window.styleMask.insert(.fullSizeContentView)
        window.isMovableByWindowBackground = false
        window.isOpaque = true
        window.backgroundColor = NSColor(ColimaTheme.shellBackground)
    }
}
