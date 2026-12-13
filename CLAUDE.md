# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project

Native macOS (14+) menu bar + desktop window app for managing Colima profiles, containers, and images. Built in pure Rust using `eframe`/`egui`, `tray-icon`, and `tokio`. It executes external `colima` and `docker` CLIs directly via `tokio::process::Command` without shell interpolation.

## Commands

If `cargo` is not on the default shell `PATH`, add `/opt/homebrew/opt/rustup/bin` to `PATH` (and export `CARGO_HTTP_CAINFO="$SSL_CERT_FILE"` when behind a local proxy CA).

```bash
# Check & build
cargo check
cargo build --release

# All tests (offline: MockRunner + fixtures + headless egui smoke tests, no Colima VM needed)
cargo test

# One integration test suite or test
cargo test --test container_store_tests
cargo test --test ui_smoke_tests

# Lint
cargo clippy --all-targets -- -D warnings

# Self-check binary smoke test
./target/release/colima-ui --self-check

# Release DMG (unsigned smoke test; signed/notarized flags in README)
./scripts/build-dmg.sh --unsigned   # outputs to build/release/
```

## Architecture

Strict 5-layer, one-directional stack; each layer only talks to the one below:

1. **UI** (`src/ui/`) – `ColimaUiApp`, `main_window`, `menubar_popover`, `profile_detail`, `containers_view`, `images_view`, `onboarding`, `sheets`, `tray`, `components`.
2. **Stores** (`src/stores/`) – thread-safe `ProfileStore`, `ContainerStore`, `ImageStore` (also owns volumes). Own UI state, visibility-scoped polling (3s/5s), and per-item in-flight locks.
3. **Services** (`src/services/`) – `ColimaService` (`colima` CLI), `TerminalLauncher` (`osascript`), and the `ContainerEngine` trait implemented by `CLIContainerEngine`:
   - `CLIContainerEngine::docker(...)` → `docker --context <ctx>` (docker runtime)
   - `CLIContainerEngine::nerdctl(...)` → `colima nerdctl -p <profile> --` (containerd runtime)
   Backend differences are expressed via `ContainerEngineCapabilities` (e.g. nerdctl has no `system df` or volume in-use filter).
4. **Models** (`src/models/`) – `Deserialize` value types parsed from CLI JSON / JSON-lines output (`decode_json_lines`).
5. **Core** (`src/core/`) – `CommandRunner` trait (`ProcessRunner` in prod), `BinaryLocator` (finds `colima`/`docker` in `/opt/homebrew/bin`, `/usr/local/bin`, or user overrides from Settings), `AppSettings`, `LaunchAtLoginManager`, `ByteSizeParser`, `ColimaPalette`.

Key rule: **all CLI execution goes through `CommandRunner`** with argument arrays passed straight to `tokio::process::Command` without shell strings.

## Tests

- Unit/integration tests live in `tests/` (`tests/common/mod.rs` provides `MockRunner`, `MockBinaryLocator`, and `load_fixture`).
- CLI output fixtures live in `tests/fixtures/` (captured `colima`/`docker` JSON and JSON-lines).
- Headless UI rendering tests in `tests/ui_smoke_tests.rs` exercise every screen and modal in Dark and Light modes via `egui::Context::run_ui`.

## Design

UI design tokens and rules are in `design-system/colima-ui/MASTER.md`. In code, theme values live in `src/core/theme.rs` and shared components in `src/ui/components.rs`.
