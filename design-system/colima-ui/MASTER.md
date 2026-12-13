# Design System Master File

> **LOGIC:** When building a specific page, first check `design-system/pages/[page-name].md`.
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
| Card | `#FFFFFF`, borderless | `surface` |
| Inset / tile / pill | `#F2F3FE` | `surface_inset` |
| Text | `#151B2D` / `#43474E` | `text_primary` / `text_secondary` |
| Divider / outline | `#E5E7F1` / `#C3C7D0` | `border` / `border_strong` |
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

No shadows: cards sit flat on the canvas.

---

## Component Specs

### Buttons

```css
/* Primary Button */
.btn-primary {
  background: #22C55E;
  color: #0F172A;
  padding: 12px 24px;
  border-radius: 8px;
  font-weight: 600;
  transition: all 200ms ease;
  cursor: pointer;
}

.btn-primary:hover {
  opacity: 0.9;
  transform: translateY(-1px);
}

/* Secondary Button */
.btn-secondary {
  background: transparent;
  color: #F8FAFC;
  border: 2px solid #1E293B;
  padding: 12px 24px;
  border-radius: 8px;
  font-weight: 600;
  transition: all 200ms ease;
  cursor: pointer;
}
```

### Cards

```css
.card {
  background: #0F172A;
  border-radius: 12px;
  padding: 24px;
  box-shadow: var(--shadow-md);
  transition: all 200ms ease;
  cursor: pointer;
}

.card:hover {
  box-shadow: var(--shadow-lg);
  transform: translateY(-2px);
}
```

### Inputs

```css
.input {
  padding: 12px 16px;
  border: 1px solid #E2E8F0;
  border-radius: 8px;
  font-size: 16px;
  transition: border-color 200ms ease;
}

.input:focus {
  border-color: #1E293B;
  outline: none;
  box-shadow: 0 0 0 3px #1E293B20;
}
```

### Modals

```css
.modal-overlay {
  background: rgba(0, 0, 0, 0.5);
  backdrop-filter: blur(4px);
}

.modal {
  background: white;
  border-radius: 16px;
  padding: 32px;
  box-shadow: var(--shadow-xl);
  max-width: 500px;
  width: 90%;
}
```

---

## Style Guidelines

**Style:** Dark Mode (OLED)

**Keywords:** Dark theme, low light, high contrast, deep black, midnight blue, eye-friendly, OLED, night mode, power efficient

**Best For:** Night-mode apps, coding platforms, entertainment, eye-strain prevention, OLED devices, low-light

**Key Effects:** Minimal glow (text-shadow: 0 0 10px), dark-to-light transitions, low white emission, high readability, visible focus

### Page Pattern

**Pattern Name:** FAQ/Documentation Landing

- **Conversion Strategy:** Reduce support tickets. Track search analytics. Show related articles. Contact escalation path.
- **CTA Placement:** Search bar prominent + Contact CTA for unresolved questions
- **Section Order:** Hero with search bar > Popular categories > FAQ accordion > Contact/support CTA

---

## Motion

**Scroll Reveal** (Subtle) — Trigger: scroll (viewport enter) | Duration: 300-400ms | Easing: `power1.out`

```js
gsap.from(el, { opacity: 0, y: 12, duration: 0.35, ease: 'power1.out', scrollTrigger: { trigger: el, start: 'top 90%', toggleActions: 'play none none reverse' } });
```

**Framework notes:** Requires the ScrollTrigger plugin registered once via gsap.registerPlugin(ScrollTrigger); Use matchMedia('(prefers-reduced-motion: reduce)') to skip non-essential motion and render the final state immediately

- ✅ Keep the y offset small (8-16px) so it reads as a fade, not a slide
- ❌ Don't reveal below-the-fold content needed for SEO/crawlers as invisible-by-default without a no-JS fallback
- ⚡ toggleActions 'play none none reverse' avoids re-triggering on every scroll direction change

---

## Anti-Patterns (Do NOT Use)

- ❌ Light mode default
- ❌ Slow performance

### Additional Forbidden Patterns

- ❌ **Emojis as icons** — Use SVG icons (Heroicons, Lucide, Simple Icons)
- ❌ **Missing cursor:pointer** — All clickable elements must have cursor:pointer
- ❌ **Layout-shifting hovers** — Avoid scale transforms that shift layout
- ❌ **Low contrast text** — Maintain 4.5:1 minimum contrast ratio
- ❌ **Instant state changes** — Always use transitions (150-300ms)
- ❌ **Invisible focus states** — Focus states must be visible for a11y

---

## Pre-Delivery Checklist

Before delivering any UI code, verify:

- [ ] No emojis used as icons (use SVG instead)
- [ ] All icons from consistent icon set (Heroicons/Lucide)
- [ ] `cursor-pointer` on all clickable elements
- [ ] Hover states with smooth transitions (150-300ms)
- [ ] Light mode: text contrast 4.5:1 minimum
- [ ] Focus states visible for keyboard navigation
- [ ] `prefers-reduced-motion` respected
- [ ] Responsive: 375px, 768px, 1024px, 1440px
- [ ] No content hidden behind fixed navbars
- [ ] No horizontal scroll on mobile
