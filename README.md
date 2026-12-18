# Colima

Native macOS menu bar and desktop application for managing [Colima](https://github.com/abiosoft/colima) profiles, containers, and images without leaving the GUI.

Built in pure Rust (`eframe` / `egui`, `tray-icon`, `tokio`) for macOS 14 Sonoma+ (Apple Silicon & Intel).

## Features

- **Menu Bar Popover (`360×600`) & Native Tray Menu**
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
  - Right-hand Inspector with live Logs streaming (`--follow`, search, copy, clear), CPU & Memory sparkline charts + Net/Block I/O, Inspect (with secret masking for `PASSWORD`, `SECRET`, `TOKEN`, `KEY` env vars), and Exec shell in `Terminal.app`
  - Clickable published port chips opening `http://localhost:<port>`
  - Supports both Docker runtime (`docker --context`) and containerd runtime (`colima nerdctl -p <profile> --`)
- **Image Management**
  - List images with "In use" tracking against active containers
  - Pull images with per-layer progress parsing and cancellation
  - Run container sheet with port mappings, environment variables, folder-picker volume mounts, restart policy, `--rm`, detached mode, and live `docker run` preview
  - Tag, inspect, layer history, disk usage summary (`docker system df`), and dangling / unused prune
  - Volumes list on the Images page with remove and "prune unused volumes" (`volume prune -a`, strong confirmation)
- **Native macOS Integration**
  - Keyboard shortcuts: `⌘N` New profile, `⌘R` Refresh, `⌘L` Logs, `⌘,` Settings, `⌘Q` Quit
  - Launch at Login via `~/Library/LaunchAgents/com.colimaui.app.plist`
  - Binary path overrides in Settings (`colima` / `docker`)
  - Closing the main window with the red button quits the app, including its menu bar icon. Running VMs and containers stay up.
  - If an operation is in progress, choose **Keep Open** to let it finish or **Quit Anyway** to exit.

## Runtime Dependencies

The desktop app invokes the external `colima` and `docker` CLIs directly. Install both via Homebrew:

```bash
brew install colima docker
```

If `colima` is not found in `/opt/homebrew/bin` or `/usr/local/bin`, the app displays an onboarding screen with installation instructions and lets you configure custom binary paths in **Settings**.

## Architecture

The app follows a strict 5-layer unidirectional architecture where each layer only communicates with the layer immediately below it:

```
┌──────────────────────────────────────────────────────────┐
│ 1. UI (src/ui/)                                          │
│    ColimaUiApp, MainWindow, MenuBarPopover, Views,       │
│    Sheets, TrayController                                │
├──────────────────────────────────────────────────────────┤
│ 2. Stores (src/stores/)                                  │
│    ProfileStore, ContainerStore, ImageStore              │
│    (UI state, 3s/5s visibility-scoped polling, locks)    │
├──────────────────────────────────────────────────────────┤
│ 3. Services / Engines (src/services/)                    │
│    ColimaService, ContainerEngine (CLIContainerEngine),  │
│    TerminalLauncher                                      │
├──────────────────────────────────────────────────────────┤
│ 4. Models (src/models/)                                  │
│    ColimaProfile, ColimaStatus, Container, DockerImage   │
├──────────────────────────────────────────────────────────┤
│ 5. Core (src/core/)                                      │
│    CommandRunner (ProcessRunner), BinaryLocator,         │
│    AppSettings, LaunchAtLoginManager, Theme              │
└──────────────────────────────────────────────────────────┘
```

All CLI execution flows through `CommandRunner` (`ProcessRunner` in production, `MockRunner` in tests) passing argument arrays (`&[String]`) directly to `tokio::process::Command` without shell interpolation.

## Building & Testing

### Prerequisites

- macOS 14.0+
- Rust toolchain (`rustc` / `cargo`, edition 2024)

### Check & Build

```bash
cargo check
cargo build --release
```

### Run Unit & Headless UI Tests

All tests run offline using `MockRunner`, captured JSON/text fixtures, and headless `egui` frames—no running Colima VM is required:

```bash
cargo test
cargo clippy --all-targets -- -D warnings
```

## Distribution, Signing & Notarization

### Local Unsigned Smoke-Test DMG

```bash
./scripts/build-dmg.sh --unsigned
```

### Signed & Notarized DMG

```bash
./scripts/build-dmg.sh \
  --sign-identity "Developer ID Application: Your Name (YOURTEAMID)" \
  --team-id "YOURTEAMID" \
  --notary-profile "colima-ui-notary"
```

Output artifacts are written to `build/release/` (`Colima.app` and `Colima-<version>.dmg`) along with a SHA-256 checksum.
