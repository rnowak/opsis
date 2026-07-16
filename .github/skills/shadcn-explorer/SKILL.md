---
name: shadcn-explorer
description: "Explore and understand the upstream shadcn-ui/ui repository structure. Use when: investigating how shadcn implements a component, checking upstream theme data, understanding the registry/style/base architecture, finding raw GitHub URLs for shadcn resources, or debugging CSS class differences between opsis and upstream."
argument-hint: 'What to look up — e.g. "how does shadcn define the card component", "what theme vars does the blue theme set", "list all styles", "show the build-registry pipeline"'
---

# shadcn Explorer

Navigate and understand the upstream [shadcn-ui/ui](https://github.com/shadcn-ui/ui) monorepo
to inform opsis component development and CSS sync.

## When to Use

- Understanding how a specific component is implemented upstream
- Checking what CSS variables a theme or base color defines
- Investigating new styles (luma, lyra, maia, sera, vega) before adding to opsis
- Debugging differences between opsis CSS output and shadcn.com
- Verifying that our sync script's output matches upstream intentions
- Understanding the registry system, CLI, or build pipeline

## Repository Layout

The shadcn-ui/ui repo is a monorepo. Key areas for opsis:

```
shadcn-ui/ui/
├── apps/v4/                          ← The shadcn.com v4 website
│   ├── app/globals.css               ← Master CSS (base layer rules, :root/.dark vars)
│   ├── registry/
│   │   ├── themes.ts                 ← SOURCE OF TRUTH: 24 theme palettes (oklch)
│   │   ├── base-colors.ts            ← Filters themes.ts → 7 gray-family base colors
│   │   ├── config.ts                 ← Design system config schema + buildRegistryTheme()
│   │   ├── styles/
│   │   │   ├── style-nova.css        ← CN class definitions for Nova style
│   │   │   ├── style-mira.css        ← CN class definitions for Mira style
│   │   │   ├── style-lyra.css        ← CN class definitions for Lyra style
│   │   │   ├── style-maia.css        ← CN class definitions for Maia style
│   │   │   ├── style-luma.css        ← CN class definitions for Luma style
│   │   │   ├── style-sera.css        ← CN class definitions for Sera style
│   │   │   └── style-vega.css        ← CN class definitions for Vega style
│   │   ├── bases/                    ← Component source (base, radix variants)
│   │   └── _legacy-styles.ts         ← Old style definitions (new-york, default)
│   ├── components/
│   │   ├── active-theme.tsx          ← Runtime theme class application
│   │   ├── theme-customizer.tsx      ← Theme picker UI
│   │   └── theme-provider.tsx        ← next-themes wrapper
│   ├── lib/themes.ts                 ← Theme utility functions for the website
│   └── scripts/build-registry.mts    ← Registry build pipeline
│
├── packages/shadcn/                  ← The `shadcn` npm package
│   ├── dist/tailwind.css             ← Animations, custom variants, utilities
│   └── src/styles/                   ← Style transform utilities
│
└── apps/www/                         ← Legacy v3 website (being phased out)
```

## Theme Architecture

### Three concepts

| Concept | What it sets | Count | Example |
|---------|-------------|-------|---------|
| **Base color** | ALL 32 CSS vars (background, foreground, card, border, etc.) | 7 | neutral, stone, zinc, mauve, olive, mist, taupe |
| **Theme/Accent** | 11 CSS vars (primary, secondary, chart-1..5, sidebar-primary) | 17 | blue, red, green, amber, cyan, emerald, etc. |
| **Style** | CN class definitions (`.cn-button`, `.cn-card`, etc.) | 7 | nova, mira, lyra, maia, luma, sera, vega |

### How they combine

From `config.ts → buildRegistryTheme()`:

```ts
// Base color provides all vars
const lightVars = { ...baseColor.cssVars.light };
// Theme/accent overlays primary + chart + sidebar-primary
Object.assign(lightVars, theme.cssVars.light);
// Chart color can be overridden independently
for (let i = 1; i <= 5; i++) {
  if (chartTheme?.cssVars?.light?.[`chart-${i}`]) {
    lightVars[`chart-${i}`] = chartTheme.cssVars.light[`chart-${i}`];
  }
}
```

In opsis, this merge happens via CSS cascade:
- `.theme-zinc` sets all 32 vars
- `.accent-blue` overrides the 11 accent vars
- Both classes are applied to `<html>` simultaneously

### Base colors vs themes

`base-colors.ts` is just a filter:
```ts
export const BASE_COLORS = THEMES.filter((theme) =>
  ["neutral", "stone", "zinc", "mauve", "olive", "mist", "taupe"].includes(theme.name)
)
```

All 24 entries in `themes.ts` have the same TypeScript type (`RegistryItem`). The
distinction is purely by var count: base colors have 32 vars, accent themes have 11.

## Raw GitHub URLs

To fetch any file at a specific ref (branch, tag, or commit SHA):

```
https://raw.githubusercontent.com/shadcn-ui/ui/{ref}/apps/v4/registry/themes.ts
https://raw.githubusercontent.com/shadcn-ui/ui/{ref}/apps/v4/registry/base-colors.ts
https://raw.githubusercontent.com/shadcn-ui/ui/{ref}/apps/v4/registry/styles/style-nova.css
https://raw.githubusercontent.com/shadcn-ui/ui/{ref}/apps/v4/app/globals.css
https://raw.githubusercontent.com/shadcn-ui/ui/{ref}/apps/v4/registry/config.ts
```

Use `{ref}` = `main` for latest, or a commit SHA to pin.

To list files in a directory via API:
```
https://api.github.com/repos/shadcn-ui/ui/contents/apps/v4/registry/styles?ref=main
```

## Opsis Sync Script

Opsis has `scripts/sync-upstream.mjs` which:

1. Fetches `themes.ts` + `base-colors.ts` from GitHub
2. Parses the TypeScript data (regex-based, no ts-morph needed)
3. Generates `crates/leptos-opsis/style/themes.css` with:
   - `:root` / `.dark` for neutral (default)
   - `.theme-{name}` / `.theme-{name}.dark` for other base colors
   - `.accent-{name}` / `.accent-{name}.dark` for accent themes
4. Fetches all `style-*.css` files verbatim
5. Writes `.upstream-sync.json` with commit SHA and metadata

Run: `npm run sync` to update, `npm run sync:check` for dry-run.

## Style CSS Structure

Each `style-*.css` file is a single CSS rule scoped by `.style-{name}`:

```css
.style-nova {
  /* MARK: Accordion */
  .cn-accordion-item { @apply not-last:border-b; }
  .cn-accordion-trigger { @apply focus-visible:ring-ring/50 ...; }
  /* ... hundreds of .cn-* classes ... */
}
```

These use `@apply` to expand Tailwind utilities. Opsis's Tailwind build resolves
`@apply` into compiled CSS. The resulting `crates/leptos-opsis/dist/opsis.css` contains pure CSS rules
with `var(--color-*)` references.

## Theme Variable Reference

### Base color vars (32 per theme)

```
background, foreground, card, card-foreground, popover, popover-foreground,
primary, primary-foreground, secondary, secondary-foreground,
muted, muted-foreground, accent, accent-foreground,
destructive, border, input, ring,
chart-1..5, radius,
sidebar, sidebar-foreground, sidebar-primary, sidebar-primary-foreground,
sidebar-accent, sidebar-accent-foreground, sidebar-border, sidebar-ring
```

### Accent/theme vars (11 per theme)

```
primary, primary-foreground, secondary, secondary-foreground,
chart-1..5, sidebar-primary, sidebar-primary-foreground
```

### Extra vars (opsis-specific, from upstream globals.css)

Added to the neutral default block only:
```
destructive-foreground, surface, surface-foreground,
code, code-foreground, code-highlight, code-number,
selection, selection-foreground
```

## Component Lookup

To find a specific component's CN classes, search the style CSS:

```bash
# Find card classes in nova style
grep "cn-card" crates/leptos-opsis/style/vendored/style-nova.css
```

To check how upstream implements a component in React:
```
apps/v4/registry/bases/radix/ui/{component}.tsx   ← Radix-based
apps/v4/registry/bases/base/ui/{component}.tsx     ← Base UI-based
```

## Important Patterns

1. **CN class naming**: `.cn-{component}` for base, `.cn-{component}-variant-{name}` for variants
2. **Data attributes**: shadcn uses `data-slot` for targeting child elements (e.g., `*:data-[slot=alert-action]`)
3. **Custom variants**: `data-open`, `data-closed`, `data-checked` etc. defined in `tailwind.css` (vendored from `packages/shadcn/src/tailwind.css`)
4. **Dark mode**: `.dark` class on ancestor, with `@custom-variant dark (&:is(.dark *))` in Tailwind config
