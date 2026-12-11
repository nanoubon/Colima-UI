# Colima UI

Native macOS menu bar and desktop application for managing [Colima](https://github.com/abiosoft/colima) profiles, containers, and images without leaving the GUI.

Built with pure Swift and SwiftUI for macOS 14 Sonoma+ (Apple Silicon & Intel) with zero third-party dependencies.

## Features

- **Menu Bar Popover (`360×600`)**
  - Live profile status cards with runtime, VM type, architecture, CPU, memory, and disk summary
  - Quick Start / Stop / Restart controls with per-item in-flight locking
  - Running containers preview (up to 5 per running profile) with quick Stop and published port links
  - Docker context switcher, New Profile shortcut, Open Main Window, and Quit guard
- **Profile Management**
  - Create, start, stop, restart, and delete Colima profiles (strong confirmation requiring profile name on delete)
  - Built-in `colima.yaml` config editor with save/reload and restart reminder
  - Live streaming output console for `start` / `restart` commands with copy & cancel support
  - Open SSH shell in `Terminal.app`
- **Container Management**
  - Compose project grouping (`com.docker.compose.project`) with collapsible group actions (Start all, Stop all, Remove all) + Standalone group
  - Start, Stop, Restart, Pause/Unpause, Kill, Remove, Prune, and bulk multi-select Stop/Remove
  - Right-hand Inspector with live Logs streaming (`--follow`, search, copy, clear), Swift Charts CPU & Memory sparklines + Net/Block I/O, Inspect (with secret masking for `PASSWORD`, `SECRET`, `TOKEN`, `KEY` env vars), and Exec shell in `Terminal.app`
  - Clickable published port chips opening `http://localhost:<port>`
  - Supports both Docker runtime (`docker --context`) and containerd runtime (`colima nerdctl -p <profile>`)
- **Image Management**
  - List images with "In use" tracking against active containers
  - Pull images with per-layer progress parsing and cancellation
  - Run container sheet with port mappings, environment variables, folder-picker volume mounts, restart policy, `--rm`, detached mode, and live `docker run` preview
  - Tag, inspect, layer history, disk usage summary (`docker system df`), and dangling / unused prune
  - Volumes list on the Images page with remove and "prune unused volumes" (`volume prune -a`, strong confirmation)
- **Native macOS Integration**
  - Keyboard shortcuts: `⌘N` New profile, `⌘R` Refresh, `⌘L` Logs
  - Launch at Login via `SMAppService.mainApp`
  - Binary path overrides in Settings (`colima` / `docker`)
  - Quit confirmation prompt when background operations are active

## Runtime Dependencies

Colima UI invokes the external `colima` and `docker` CLIs directly (App Sandbox is disabled so external binaries can be executed).

Install both via Homebrew:

```bash
brew install colima docker
```

If `colima` is not found in `/opt/homebrew/bin` or `/usr/local/bin`, Colima UI displays an onboarding screen with installation instructions and lets you configure custom binary paths in **Settings**.

## Architecture

Colima UI follows a strict 5-layer unidirectional architecture where each layer only communicates with the layer immediately below it:

```
┌──────────────────────────────────────────────────────────┐
│ 1. Views (SwiftUI)                                       │
│    MenuBarRootView, MainWindowView, ContainersView,      │
│    ImagesView, Sheets (read-only state, send actions)    │
├──────────────────────────────────────────────────────────┤
│ 2. Stores (@Observable @MainActor)                       │
│    ProfileStore, ContainerStore, ImageStore              │
│    (UI state, 3s/5s visibility-scoped polling, locks)    │
├──────────────────────────────────────────────────────────┤
│ 3. Services / Engines (actor / protocol)                 │
│    ColimaService, ContainerEngine                        │
│    (CLIContainerEngine), TerminalLauncher                │
├──────────────────────────────────────────────────────────┤
│ 4. Models (Sendable, Decodable)                          │
│    ColimaProfile, ColimaStatus, Container, DockerImage   │
├──────────────────────────────────────────────────────────┤
│ 5. Core (CommandRunner protocol)                         │
│    ProcessRunner / MockRunner, BinaryLocator, AppLogger  │
└──────────────────────────────────────────────────────────┘
```

All CLI execution flows through `CommandRunner` (`ProcessRunner` in production, `MockRunner` in unit tests) passing argument arrays (`[String]`) directly to `Foundation.Process` without shell interpolation.

## Building & Testing

### Prerequisites

- macOS 14.0+
- Xcode 16+ (Swift 6.0)

### Build (Debug)

```bash
DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer \
  xcodebuild -project ColimaUI.xcodeproj -scheme ColimaUI -configuration Debug -destination 'platform=macOS' clean build
```

### Run Unit Tests

All unit tests run offline using `MockRunner` and captured JSON/text fixtures—no running Colima VM is required:

```bash
DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer \
  xcodebuild -project ColimaUI.xcodeproj -scheme ColimaUI -configuration Debug -destination 'platform=macOS' test
```

### Build (Release)

```bash
DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer \
  xcodebuild -project ColimaUI.xcodeproj -scheme ColimaUI -configuration Release -destination 'platform=macOS' build
```

## Distribution, Signing & Notarization

Because Colima UI disables the App Sandbox (`com.apple.security.app-sandbox = false`) to execute `colima` and `docker`, it is distributed outside the Mac App Store as a signed and notarized `.dmg`.

### Local Unsigned Smoke-Test DMG

```bash
./scripts/build-dmg.sh --unsigned
```

### Signed & Notarized DMG

1. Store your notarization credentials in the macOS Keychain once:

   ```bash
   xcrun notarytool store-credentials "colima-ui-notary" \
     --apple-id "you@example.com" \
     --team-id "YOURTEAMID" \
     --password "app-specific-password"
   ```

2. Build, sign with Hardened Runtime, package into a `.dmg`, notarize, and staple:

   ```bash
   ./scripts/build-dmg.sh \
     --sign-identity "Developer ID Application: Your Name (YOURTEAMID)" \
     --team-id "YOURTEAMID" \
     --notary-profile "colima-ui-notary"
   ```

Output artifacts are written to `build/release/` (`ColimaUI.xcarchive` and `ColimaUI-<version>.dmg`) along with a SHA-256 checksum.
