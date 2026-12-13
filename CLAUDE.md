# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project

Native macOS (14+) menu bar + window app for managing Colima profiles, containers and images. Pure Rust (edition 2024): `eframe`/`egui` for UI, `tray-icon` for the menu bar, `tokio` for async. It shells out to the external `colima` and `docker` CLIs. (It was a Swift/SwiftUI app before commit `12c8c52`. Ignore any leftover Swift, Xcode or `ColimaUI/` references.)

## Commands

```bash
cargo check
cargo run                                   # launch the app; RUST_LOG=debug for more tracing
cargo run -- --self-check                   # headless: print resolved colima/docker paths + profile count, then exit
cargo test                                  # all tests, offline (MockRunner + fixtures + headless egui), no Colima VM needed
cargo test --test container_store_tests     # one test file in tests/
cargo test --test container_store_tests <test_fn_name>   # one test
cargo clippy --all-targets -- -D warnings   # lint (README treats this as required)

./scripts/build-dmg.sh --unsigned           # release .app + DMG into build/release/
```

Signed/notarized DMG flags (`--sign-identity`, `--team-id`, `--notary-profile`) are in the README.

## Architecture

The library crate is `colima_ui` (`src/lib.rs`), and `src/main.rs` is a thin binary on top of it. The layers are strict and one-way: each one talks only to the layer below it.

1. **UI** (`src/ui/`): `ColimaUiApp` (`app.rs`) is the `eframe::App`. It owns a multi-thread tokio `Runtime` (`app.rs: rt`) and the stores. Closing the main window hides it; the app keeps running. The menu bar popover is a second egui viewport (`ViewportId "colima_menubar_popover"`). `tray.rs` reports native tray menu actions, which `app.rs` polls every frame. Keyboard shortcuts and the quit guard (when actions are in flight) are in `app.rs`.
2. **Stores** (`src/stores/`): `ProfileStore`, `ContainerStore`, `ImageStore` (this one also owns volumes). Each keeps its state in `Arc<Mutex<…State>>`. The UI reads it synchronously each frame (`store.state()`) and calls async store methods with `rt.spawn`. Stores track in-flight items (per-item locks), polling (5s profiles; tasks kept as `AbortHandle`s) and a `RepaintCallback` that wakes egui when state changes. `ProfileStore` picks and caches the `ContainerEngine` for each profile (`engine_cache`).
3. **Services** (`src/services/`): `ColimaService` (colima CLI, `ColimaServicing` trait) and the `ContainerEngine` trait, implemented by `CLIContainerEngine` with two constructors:
   - `CLIContainerEngine::docker(context)` runs `docker --context <ctx> …` (docker runtime)
   - `CLIContainerEngine::nerdctl(profile)` runs `colima nerdctl -p <profile> -- …` (containerd runtime)
   Backend differences are flags on `ContainerEngineCapabilities` (e.g. nerdctl has no `system df` or volume in-use info). UI should gate on capabilities, not on the engine type. `TerminalLauncher` opens SSH/exec shells in Terminal.app via AppleScript.
4. **Models** (`src/models/`): serde value types parsed from CLI JSON / JSON-lines (`json_lines.rs`).
5. **Core** (`src/core/`): `CommandRunner` trait (`ProcessRunner` in prod, on `tokio::process::Command`), `BinaryLocator` (`BinaryLocating` trait; looks in `/opt/homebrew/bin`, `/usr/local/bin`, or the Settings overrides), `AppSettings`, launch-at-login (writes a LaunchAgent plist), `theme.rs`, `CommandError`.

Key rule: **all CLI execution goes through `CommandRunner`**, with argument arrays (`&[String]`) and no shell interpolation. This is also what makes everything testable. The one place a shell string is built is the Terminal.app AppleScript path, which must use `ContainerEngineSupport::shell_escape`.

Services and stores take their dependencies as `Arc<dyn Trait>` (`CommandRunner`, `BinaryLocating`, `ColimaServicing`, `ContainerEngine`). The `live()` constructors wire up production implementations, and `new()` / `with_stores()` take test doubles.

## Tests

- Everything is an integration test in `tests/` against the public `colima_ui` API. Anything a test needs must be `pub`.
- `tests/common/mod.rs` provides `MockRunner` (records `Invocation`s, returns canned output through `set_run_handler` / `set_stream_handler`), a mock binary locator, and `load_fixture(name)`, which reads `tests/fixtures/` via `CARGO_MANIFEST_DIR`.
- `tests/ui_smoke_tests.rs` renders headless egui frames (`ctx.run_ui`) through `ColimaUiApp::with_stores(…, enable_tray = false)`. It also checks WCAG contrast ratios of theme colors, so changes to `theme.rs` can fail it.

## Design

UI design tokens and rules are in `design-system/colima-ui/MASTER.md`. Page-specific overrides would go in `design-system/colima-ui/pages/` (currently empty). In code, theme values live in `src/core/theme.rs` and shared widgets in `src/ui/components.rs`.
