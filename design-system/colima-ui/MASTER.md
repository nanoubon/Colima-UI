# Design System Master File

> **LOGIC:** When building a specific page, first check `design-system/colima-ui/pages/[page-name].md`.
> If that file exists, its rules **override** this Master file.
> If not, strictly follow the rules below.

---

**Project:** Colima
**Updated:** 2026-12-18
**Category:** Developer Tool / IDE
**Design Dials:** Motion 3/10 (Subtle) | Density 8/10 (Dense / Dashboard)

---

## Global Rules

### Direction

Use neutral gray backgrounds, soft shadows and translucent resource cards.
The profile header blends blue into mint and warm yellow. Its title stays on the dark
part of the gradient. Keep the tints quieter on list pages and in the menu bar.
Pair each status color with a text label.

### Color palette

`src/core/theme.rs` defines both appearances. Use `sky_color` for the header,
`glass` and `glass_edge` for the translucent cards, and `chip_colors` for badges.
Use black primary buttons in light mode and mint primary buttons in dark mode.

| Role | Light | Dark | Palette field |
|------|-------|------|---------------|
| Canvas | `#ECEDED` | `#16191D` | `canvas_background` |
| Sidebar | `#F3F4F4` | `#1E2328` | `shell_background` |
| Card | `#FBFBFB` | `#262C32` | `surface` |
| Inset | `#EFF0F0` | `#33393F` | `surface_inset` |
| Main text | `#12171A` | `#F7FAF9` | `text_primary` |
| Secondary text | `#444D52` | `#C9D1D4` | `text_secondary` |
| Primary buttons and selected segments | `#12191C` | `#A6F3E8` | `accent_button` |
| CPU and focus | `#269DE7` | `#5CBFFF` | `accent` |
| Memory and images | `#26B994` | `#7DE8BE` | `memory_tint` |
| Storage and volumes | `#F5946B` | `#FFB296` | `disk_tint` |
| Runtime and containers | `#1EBCAC` | `#72EDDA` | `accent_cyan` |
| Running | `#06A87B` | `#59F1C3` | `running_dot` |
| Stopped | `#ED795D` | `#FFB599` | `stopped_dot` |
| Destructive actions | `#BF3829` | `#BD382C` | `destructive_button` |
| Console | `#F8FAFA` | `#202529` | `console_background` |

The CPU and memory rings show the configured share of the host. They keep their
category colors when the VM is stopped. On narrow cards the percentage remains
visible when there is too little room for the ring.

### Typography

- **UI font:** SF Pro (`/System/Library/Fonts/SFNS.ttf`, variable font; weights pinned at
  wght 400/500/600/700 via `Weight::family()`). Sukhumvit Set supplies Thai glyphs as a
  fallback in every family. SF Pro's own Latin metrics are used; Sukhumvit's `hhea` is
  rewritten to typo metrics.
- **Code font:** SF Mono; `mono_semibold_family()` is SF Mono at wght 600 for emphasized
  values and console lines.
- **Scale:** profile title 28 SemiBold, page title 26 Bold; sheet title 20 SemiBold (sections 15); card title 15–17 SemiBold;
  stat value 26 Medium; buttons 13 Medium/SemiBold; body 13; captions 11–12, uppercase
  captions with letter spacing. No text below 11px.

### Layout and Spacing

| Token | Value |
|-------|-------|
| Window | default 1280x860, refitted on the first frame the monitor size is known to (monitor − 160, monitor − 120) clamped to 1080–1440 x 680–960; minimum 1080x680 |
| Sidebar | 264 wide; source-list style rows |
| Page margins | 28 horizontal, 20 top |
| Section gap | 16 between header, tabs and card rows |
| Card gap | 16 between cards; card padding 20 |
| Radius | window 18, sky header 28, card 22, control 15, tile 16, chips/badges 14, copy buttons capsule |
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
- Pair category colors with labels or icons. Give the primary action a solid high-contrast fill.
- Avoid nested cards: at most one card level; inner groups use inset fills or dividers.
- Long text truncates (with a hover tooltip) inside a width that leaves room for the
  controls beside it; it never pushes badges or buttons off their place.
- List-row hover is drawn from the current frame's pointer (reserve a background shape,
  fill it after layout), never from last frame's hover state.

## Components (`src/ui/components.rs`)

- **Chips and badges** (`meta_chip`, `status_pill`, `profile_status_badge`,
  `container_state_badge`): one size: 12px Medium (mono only for identifiers), padding
  8x3, radius 14, 3px status dot.
- **`inset_tile`**: the panel for content that already sits inside a card (inspector
  stats, inspect sections, charts): inset fill, hairline border, no shadow.
- **`stat_card` / `sparkline_chart_card`**: built on `inset_tile`; values wrap but are laid
  out left-aligned, never justified (justified `ui.columns` spreads wrapped glyphs).
- **`port_chip`**: published port that opens in the browser; mono label plus a drawn
  external-link icon, hover fill, focus ring, disabled while the container is stopped.
- **`notice_banner`**: drawn alert / check-circle icon and a compact Dismiss button.
- **Sidebar**: the selected profile is a translucent card with its nav (Overview, Containers,
  Images); other profiles are borderless rows (dot, name, runtime chip, tinted play/stop,
  one-line summary with the status for stopped profiles).
