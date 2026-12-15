# Design System Master File

> **LOGIC:** When building a specific page, first check `design-system/colima-ui/pages/[page-name].md`.
> If that file exists, its rules **override** this Master file.
> If not, strictly follow the rules below.

---

**Project:** Colima UI
**Generated:** 2026-12-11 21:54:25
**Category:** Developer Tool / IDE
**Design Dials:** Motion 3/10 (Subtle) | Density 8/10 (Dense / Dashboard)

---

## Global Rules

### Color Palette

Spec: `pages/overview-mockup.png`. Code: `src/core/theme.rs` (`ColimaPalette::light` / `dark`). Light values:

| Role | Hex | Palette field |
|------|-----|---------------|
| Primary (buttons, selected text) | `#13345C` | `accent_button`, `accent_text` |
| On Primary | `#FFFFFF` | `on_accent` |
| Gauge ring | `#296194` on `#EBEDFD` | `accent_cyan`, `surface_hover` |
| Canvas (page) | `#FAF8FE` | `canvas_background` |
| Sidebar | `#F2F3FE` | `shell_background` |
| Card | `#FFFFFF`, 1px hairline border | `surface`, `border` |
| Inset / tile / pill | `#F2F3FE` | `surface_inset` |
| Text | `#151B2D` / `#43474E` | `text_primary` / `text_secondary` |
| Divider / outline / control | `#E5E7F1` / `#C3C7D0` / `#8C93A4` | `border` / `border_strong` / `control_border` |
| Running pill | `#DCF9E8` text `#295E48` | `running_fill` / `running_text` |
| Stopped pill | `#EBEDFD` | `stopped_fill` |
| Destructive tonal | `#F9DBD7` text `#8C1D18` | `destructive_fill` / `destructive` |
| Console | `#2A3042`, accent `#A8C8FA` | `console_background`, `console_info_text` |

Dark mode mirrors these roles (accent `#A8C8FA`, canvas `#121318`, card `#1E2029`). The contrast test in `tests/ui_smoke_tests.rs` guards both.

### Typography

- **UI font:** Sukhumvit Set (macOS system font) in four weights: Regular (Text), Medium, SemiBold, Bold (`Weight::family()`). Line height uses the OS/2 typo metrics (~1.18em).
- **Code font:** SF Mono; `mono_semibold_family()` is SF Mono at wght 600 for emphasized values and console lines.
- **Scale:** page title 28 Bold; card titles 18 SemiBold; stat values 21 Medium; buttons 14 SemiBold; body 13-14; uppercase captions 13 (14 inside tiles) with letter spacing.

### Layout and Spacing

| Token | Value |
|-------|-------|
| Window | 1369x1095 default, 1280x720 minimum |
| Sidebar | 272 wide; margins 25 / 26, top 55 (traffic lights sit above) |
| Page margins | left 34, right 32, top 33 |
| Row gap | 26 between header, tabs and card rows |
| Card gap | 18 between cards in a row; card padding 25-26 |
| Radius | card 14, button 10, tile 8, pill 6 |
| Heights | button 36, icon button 32, tabs track 36, stat card 139, tile 110 |

No shadows: cards sit flat on the canvas with a subtle `1px` hairline border (`border` in dark mode, `border` at 75% alpha in light mode).

## Rules

- Icons are drawn shapes (`UiIcon`, `paint_icon`), never emoji.
- Every clickable control shows the `PointingHand` cursor on hover.
- Every focusable control draws a visible focus ring (`paint_focus_ring`).
- Text contrast is at least 4.5:1 in light and dark mode. `tests/ui_smoke_tests.rs` checks the palette pairs.
- Text is at least 12px.
