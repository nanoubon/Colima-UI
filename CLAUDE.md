# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project

Native macOS (14+) menu bar + window app for managing Colima profiles, containers and images. Pure Swift 6 / SwiftUI, zero third-party dependencies. It shells out to the external `colima` and `docker` CLIs, so the App Sandbox is disabled (`ColimaUI/App/ColimaUI.entitlements`).

## Commands

All `xcodebuild` calls assume `DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer` (Xcode 16+).

```bash
# Build
xcodebuild -project ColimaUI.xcodeproj -scheme ColimaUI -configuration Debug -destination 'platform=macOS' build

# All tests (offline: MockRunner + fixtures, no Colima VM needed)
xcodebuild -project ColimaUI.xcodeproj -scheme ColimaUI -configuration Debug -destination 'platform=macOS' test

# One suite / one test (Swift Testing identifiers)
xcodebuild ... test -only-testing:ColimaUITests/ContainerStoreTests
xcodebuild ... test -only-testing:'ColimaUITests/ContainerStoreTests/<testFunctionName>()'

# Release DMG (unsigned smoke test; signed/notarized flags in README)
./scripts/build-dmg.sh --unsigned   # outputs to build/release/
```

There is no linter configured.

## Architecture

Strict 5-layer, one-directional stack; each layer only talks to the one below:

1. **Views** (`ColimaUI/Views/{MenuBar,Window,Sheets,Components}`) – read store state, send actions.
2. **Stores** (`ColimaUI/Stores`) – `@Observable @MainActor` `ProfileStore`, `ContainerStore`, `ImageStore` (also owns volumes). Own UI state, visibility-scoped polling (3s/5s), and per-item in-flight locks.
3. **Services** (`ColimaUI/Services`) – `ColimaService` (colima CLI) and the `ContainerEngine` protocol, implemented by `CLIContainerEngine` with two factories:
   - `.docker(contextName:)` → `docker --context <ctx>` (docker runtime)
   - `.nerdctl(profileName:)` → `colima nerdctl -p <profile>` (containerd runtime)
   `ProfileStore.engine(for:)` picks the backend from the profile's runtime and caches it. Backend differences are expressed via `ContainerEngineCapabilities` (e.g. nerdctl has no `system df`); UI should gate features on capabilities, not on engine type.
4. **Models** (`ColimaUI/Models`) – `Sendable`/`Decodable` value types parsed from CLI JSON / JSON-lines output (`JSONLinesParser`).
5. **Core** (`ColimaUI/Core`) – `CommandRunner` protocol (`ProcessRunner` in prod), `BinaryLocator` (finds `colima`/`docker` in `/opt/homebrew/bin`, `/usr/local/bin`, or user overrides from Settings), `AppLogger`, `Theme`.

Key rule: **all CLI execution goes through `CommandRunner`** with argument arrays passed straight to `Foundation.Process` — never build shell strings. This is also what makes everything testable.

## Tests

- Framework is **Swift Testing** (`import Testing`, `@Test`, `#expect`), not XCTest.
- `ColimaUITests/Mocks/MockRunner.swift` records invocations and returns canned output; `MockBinaryLocator` stubs binary paths. Store tests use local stub `ContainerEngine` actors.
- CLI output fixtures live in `ColimaUITests/Fixtures/` (captured `colima`/`docker` JSON and JSON-lines) and are loaded via `Bundle(for: BundleToken.self)`.
- The Xcode project does **not** use synchronized folders: new source, test, or fixture files must be added to `ColimaUI.xcodeproj/project.pbxproj` (target membership + resources for fixtures) or they won't compile/ship.

## Design

UI design tokens and rules are in `design-system/colima-ui/MASTER.md`; page-specific files in `design-system/colima-ui/pages/` override it. In code, theme values live in `ColimaUI/Core/Theme.swift` and shared components in `ColimaUI/Views/Components/DesignComponents.swift`.
