---
name: html-present
description: >
  Generate a self-contained, single-file HTML page in a minimal light design style to present
  information visually — workflows, guides, reports, comparisons, decision trees, reference
  docs, or other structured content. Use when the user asks to "create an HTML", "make a visual
  guide", "show this as a page", "present this as a polished light-themed page", or share
  structured information as a standalone webpage. Output has no external dependencies and opens
  directly in a browser.
---

## Design System

Use a native system font stack. Keep all styles inline in `<style>` and load no remote resources.

### Color tokens (CSS variables)

```css
--bg: #ffffff;        --bg2: #fafafa;
--border: #eaeaea;    --border2: #d4d4d4;
--text: #000000;      --muted: #666666;    --hint: #767676;
--blue: #0070f3;      --blue-bg: #f0f7ff;
--green: #0ba360;     --green-bg: #f0fdf6;
--purple: #7928ca;    --purple-bg: #f9f2ff;
--amber: #f5a623;     --amber-bg: #fffbf0;
--red: #e00;          --red-bg: #fff5f5;
--gray: #f2f2f2;
```

### Core components

| Component | Key styles |
|-----------|-----------|
| Page | `max-width: 960px; margin: 0 auto; padding: 72px 24px 96px` |
| Card | `border: 1px solid var(--border); border-radius: 12px; padding: 24px` |
| Section label | `font-size: 11px; font-weight: 600; letter-spacing: 0.09em; text-transform: uppercase; color: var(--hint)` |
| Divider | `border: none; border-top: 1px solid var(--border)` |
| Table | `border: 1px solid var(--border); border-radius: 12px; overflow: hidden` |
| Code block | `background: var(--bg2); border: 1px solid var(--border); border-radius: 8px; font-family: monospace; font-size: 12px` |
| Pill | `height: 26px; padding: 0 12px; border: 1px solid var(--border); border-radius: 100px; font-size: 12px` |
| Badge | `height: 20px; padding: 0 8px; border-radius: 4px; font-size: 11px; font-weight: 500` |
| Callout | `border-radius: 8px; padding: 13px 16px; border: 1px solid; display: flex; gap: 10px` |

### Typography

- H1: `font-size: 36px; font-weight: 700; letter-spacing: -1px`
- Body: `font-size: 14px; line-height: 1.6`
- Muted: `color: var(--muted)` (#666)
- Always add: `-webkit-font-smoothing: antialiased`

### Layout patterns

- **2-col**: `display: grid; grid-template-columns: 1fr 1fr; gap: 12px`
- **3-col**: `display: grid; grid-template-columns: repeat(3, 1fr); gap: 12px`
- Always add `@media (max-width: 640px)` fallback to 1-col for multi-column grids

## Output rules

1. Single `.html` file, fully self-contained
2. No JavaScript unless strictly needed for interactivity
3. After writing, preview the file with an available browser or platform opener
4. Default path: the platform's temporary directory with a descriptive filename
5. `<title>` should match the page H1
6. Footer: `text-align: center; color: var(--hint); font-size: 12px; border-top: 1px solid var(--border); margin-top: 80px; padding-top: 24px`