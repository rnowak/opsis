# Theme CSS Setup Reference

This documents how to set up the shadcn/ui Tailwind foundation for a Leptos project from scratch.

## Prerequisites

```sh
npm install tailwindcss @tailwindcss/cli
```

In `Cargo.toml` (under `[[workspace.metadata.leptos]]`):
```toml
# Use tailwind-input-file, NOT style-file (which bypasses Tailwind compilation)
tailwind-input-file = "webapp/style/main.css"
```

## Source of Truth

The theme CSS is derived from the shadcn/ui manual installation guide:
```
https://ui.shadcn.com/docs/installation/manual
```

Step 4 ("Configure styles") contains the full `globals.css` content. Fetch this page and extract the CSS verbatim.

## CSS Structure

The file `webapp/style/main.css` has four sections in order:

### 1. Tailwind import
```css
@import "tailwindcss";
```

### 2. Source directive for Rust files
**Critical:** Tailwind v4 auto-detects `.html`, `.js`, `.tsx` etc. but does NOT scan `.rs` files. Without this directive, no utility classes from your Leptos components will appear in the output CSS.
```css
@source "../webapp/app/src/**/*.rs";
```

### 3. Dark mode variant
```css
@custom-variant dark (&:is(.dark *));
```

### 3. Theme registration (`@theme inline`)
Maps CSS custom properties to Tailwind color/radius utilities:
```css
@theme inline {
  --color-background: var(--background);
  --color-foreground: var(--foreground);
  --color-primary: var(--primary);
  /* ... all color and radius mappings ... */
}
```

### 4. Variable definitions (`:root` and `.dark`)
The actual color values in oklch format:
```css
:root {
  --radius: 0.625rem;
  --background: oklch(1 0 0);
  --foreground: oklch(0.145 0 0);
  /* ... */
}
.dark {
  --background: oklch(0.145 0 0);
  --foreground: oklch(0.985 0 0);
  /* ... */
}
```

### 5. Base layer
```css
@layer base {
  * {
    @apply border-border outline-ring/50;
  }
  body {
    @apply bg-background text-foreground;
  }

  /* Button press effect — subtle depress on click */
  button:active:not(:disabled) {
    @apply translate-y-px;
  }
}
```

## Additional npm Packages (Optional)

For full animation and state-variant support (needed for Tier 2+ components like Accordion, Dialog, Sheet), install and import:

```sh
npm install tw-animate-css shadcn
```

Add these imports to the top of `webapp/style/main.css` (after `@import "tailwindcss"`):
```css
@import "tw-animate-css";
@import "shadcn/tailwind.css";
```

- **`tw-animate-css`** provides enter/exit animation utilities (`animate-in`, `fade-in`, `slide-in-from-*`, `zoom-in-*`) and keyframes.
- **`shadcn/tailwind.css`** provides `@custom-variant` definitions for data-state attributes (`data-open`, `data-closed`, `data-checked`, etc.) and the `no-scrollbar` utility.

## Building CSS

`cargo leptos watch` (and `cargo leptos build`) automatically runs the Tailwind CLI when `tailwind-input-file` is set in `Cargo.toml`. No separate Tailwind watcher is needed.

**Do NOT use `style-file`** — it copies/processes CSS with Lightning CSS, which doesn't understand `@import "tailwindcss"` or Tailwind directives.

**Do NOT run `npx @tailwindcss/cli` separately** — cargo-leptos handles it. Running it externally causes race conditions.

## Color Naming Convention

shadcn uses a `background`/`foreground` pair convention. `--primary` is the **background** color (the "background" suffix is omitted), `--primary-foreground` is the **text** color to use on that background. Always pair them: `bg-primary text-primary-foreground`.

This applies to all tokens: `card`, `popover`, `destructive`, `muted`, `accent`, `secondary`, `sidebar`, `chart-*`.

## Adding Custom Colors

To add a new semantic color (e.g. `warning`):

1. Define values in `:root` and `.dark`:
   ```css
   :root { --warning: oklch(0.84 0.16 84); --warning-foreground: oklch(0.28 0.07 46); }
   .dark { --warning: oklch(0.41 0.11 46); --warning-foreground: oklch(0.99 0.02 95); }
   ```
2. Register with Tailwind in `@theme inline`:
   ```css
   --color-warning: var(--warning);
   --color-warning-foreground: var(--warning-foreground);
   ```
3. Use in components: `bg-warning text-warning-foreground`

## Swapping Themes

To use a different color scheme (e.g. from https://ui.shadcn.com/themes or https://tweakcn.com/):

1. Go to the theme picker
2. Copy the CSS variables
3. Replace the `:root` and `.dark` blocks in `webapp/style/main.css`
4. The `@theme inline` block stays the same — it just maps variable names, not values

Available base color palettes: **Neutral**, **Stone**, **Zinc**, **Mauve**, **Olive**, **Mist**, **Taupe**.

## Dark Mode Runtime

The CSS defines variables for both `:root` (light) and `.dark` (dark). The `@custom-variant dark (&:is(.dark *));` directive means `dark:` Tailwind classes activate when a parent element has class `dark`.

At runtime, the `ThemeProvider` Leptos component (`src/theme/mod.rs`) toggles the `dark` class on `<html>`. It:

- Stores the user's preference in `localStorage` key `"ui-theme"` (values: `"light"`, `"dark"`, `"system"`)
- Resolves `"system"` via `window.matchMedia("(prefers-color-scheme: dark)")`
- Runs only on the client (`#[cfg(feature = "hydrate")]`) — SSR renders without theme class

The `ModeToggle` component (same file) provides a cycling button with Lucide-style SVG icons.

This means any component using `dark:` variant classes will automatically respond to theme changes with no extra wiring.
