# Design System Master File

> **LOGIC:** When building a specific page, first check `design-system/colima-ui/pages/[page-name].md`.
> If that file exists, its rules **override** this Master file.
> If not, strictly follow the rules below.

---

**Project:** Colima UI
**Updated:** 2026-12-16 (Design System v2 — macOS-native minimal)
**Category:** Developer Tool / IDE
**Design Dials:** Motion 3/10 (Subtle) | Density 8/10 (Dense / Dashboard)

---

## Global Rules

### Direction

macOS-native minimal: neutral system grays, white cards, system blue accent, SF Pro type,
restrained color used only for status. Think System Settings / Xcode, not a web dashboard.
No gradients, no lavender tints, no decorative borders. Structure stays: Profile → Overview /
Config / Logs, Containers, Images & Volumes.

### Color Palette

Code: `src/core/theme.rs` (`ColimaPalette::light` / `dark`). Light values:

| Role | Hex | Palette field |
|------|-----|---------------|
| Accent (focus, selection, links) | `#007AFF` / text `#0066CC` | `accent`, `accent_text` |
| Primary button fill | `#0071E3`, white text | `accent_button`, `on_accent` |
| Canvas (page) | `#F5F5F7` | `canvas_background` |
| Sidebar | `#ECECEE` | `shell_background` |
| Card | `#FFFFFF`, 1px hairline border | `surface`, `border` |
| Inset / tile | `#F2F2F4` | `surface_inset` |
| Field / input fill | `#FFFFFF` | `field_fill` |
| Text | `#1D1D1F` / `#4A4A4F` / `#69696E` | `text_primary` / `text_secondary` / `text_muted` |
| Divider / outline / control | `#E5E5EA` / `#D1D1D6` / `#8E8E93` | `border` / `border_strong` / `control_border` |
| Running pill | `#E4F6E9` text `#1E7B3C` | `running_fill` / `running_text` |
| Stopped pill | `#EDEDEF` text `#48484A` | `stopped_fill` / `stopped_text` |
| Warning pill | `#FFF3DC` text `#8A5200` | `warning_fill` / `warning_text` |
| Destructive tonal | `#FBE9E8` text `#D70015` | `destructive_fill` / `destructive` |
| Destructive button | `#D70015`, white text | `destructive_button` / `on_destructive` |
| Disabled control | fill `#E9E9EB`, text `#636366` | `disabled_fill` / `disabled_text` |
| Selected sidebar row | black @ 16 alpha | `sidebar_selected_fill` |
| Console | `#232326` | `console_background` |

Dark mode mirrors these roles with system-dark neutrals: canvas `#1A1A1C`, sidebar `#222224`,
card `#262628`, elevated `#2C2C2E`, inset `#313133`, accent `#0A84FF` (button `#0A6FDB`),
text `#F2F2F4` / `#C7C7CC` / `#A0A0A6`. The contrast test in `tests/ui_smoke_tests.rs` guards
both modes (4.5:1).

### Typography

- **UI font:** SF Pro (`/System/Library/Fonts/SFNS.ttf`, variable font; weights pinned at
  wght 400/500/600/700 via `Weight::family()`). Sukhumvit Set supplies Thai glyphs as a
  fallback in every family. SF Pro's own Latin metrics are used; Sukhumvit's `hhea` is
  rewritten to typo metrics.
- **Code font:** SF Mono; `mono_semibold_family()` is SF Mono at wght 600 for emphasized
  values and console lines.
- **Scale:** page title 26 Bold; sheet title 20 SemiBold (sections 15); card title 15–17 SemiBold;
  stat value 24 Medium; buttons 13 Medium/SemiBold; body 13; captions 11–12, uppercase
  captions with letter spacing. No text below 11px.

### Layout and Spacing

| Token | Value |
|-------|-------|
| Window | default 1280x860, refitted on the first frame the monitor size is known to (monitor − 160, monitor − 120) clamped to 1080–1440 x 680–960; minimum 1080x680 |
| Sidebar | 264 wide; source-list style rows |
| Page margins | 28 horizontal, 20 top |
| Section gap | 16 between header, tabs and card rows |
| Card gap | 16 between cards; card padding 20 |
| Radius | window 18, card 14, control 10, tile 10, chips/badges 6, copy buttons capsule |
| Heights | control 30, icon button 28, tabs track 32, list row 44 |

Spacing uses the 8pt grid (`ColimaMetrics::XS/SM/MD/LG/XL`).

Shadows: cards get a barely visible drop shadow (`ColimaPalette::card_shadow`), floating
surfaces (sheets, popovers, menus) a deeper one (`floating_shadow`). Never stack shadows on
nested cards — one level of card only.

## Rules

- Icons are drawn shapes (`UiIcon`, `paint_icon`), never emoji or font glyphs for chrome
  (no `→`, `▾`, `↗` text arrows).
- Every clickable control shows the `PointingHand` cursor on hover.
- Every focusable control draws a visible focus ring (`paint_focus_ring`).
- Text contrast is at least 4.5:1 in light and dark mode; disabled controls stay legible
  (`disabled_text` on `disabled_fill` >= 4.5:1). `tests/ui_smoke_tests.rs` checks the palette.
- Color is reserved for status and the single primary action per view.
- Avoid nested cards: at most one card level; inner groups use inset fills or dividers.
- Long text truncates (with a hover tooltip) inside a width that leaves room for the
  controls beside it; it never pushes badges or buttons off their place.
- List-row hover is drawn from the current frame's pointer (reserve a background shape,
  fill it after layout), never from last frame's hover state.

## Components (`src/ui/components.rs`)

- **Chips and badges** (`meta_chip`, `status_pill`, `profile_status_badge`,
  `container_state_badge`): one size: 12px Medium (mono only for identifiers), padding
  8x3, radius 6, 3px status dot.
- **`inset_tile`**: the panel for content that already sits inside a card (inspector
  stats, inspect sections, charts): inset fill, hairline border, no shadow.
- **`stat_card` / `sparkline_chart_card`**: built on `inset_tile`; values wrap but are laid
  out left-aligned, never justified (justified `ui.columns` spreads wrapped glyphs).
- **`port_chip`**: published port that opens in the browser; mono label plus a drawn
  external-link icon, hover fill, focus ring, disabled while the container is stopped.
- **`notice_banner`**: drawn alert / check-circle icon and a compact Dismiss button.
- **Sidebar**: the selected profile is a light card with its nav (Overview, Containers,
  Images); other profiles are borderless rows (dot, name, runtime chip, tinted play/stop,
  one-line summary with the status for stopped profiles).
