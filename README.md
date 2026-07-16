# Opsis

An **experimental** UI library for [Leptos](https://leptos.dev/) 0.8.x with
components based on [shadcn/ui](https://ui.shadcn.com/).

By the way of heavy use of Codex and Copilot.

*opsis* (ὄψις) — Greek for "sight, appearance, view."

## Features

- 30+ shadcn/ui components ported to idiomatic (?) Leptos
- Lucide icon system with `icon!` macro (experimental, to be refactored out)
- Theme system: light/dark/system modes, 7 base colors, 17 accent colors, 7 UI styles
- Fully extensible: register custom base colors, accent colors, and UI styles
- Pre-compiled CSS — consumers import one file, no Tailwind processing needed
- Embedded CSS option for zero-config setups

## Components

Avatar, Badge, Breadcrumb, Button, Button Group, Card, Checkbox, Collapsible,
Command, Dialog, Dropdown Menu, Field, Input, Input Group, Item, Label, Popover,
Progress, Radio Group, Scroll Area, Select, Separator, Sheet, Sidebar, Spinner,
Switch, Table, Tabs, Toast, Toggle, Tooltip

## Quick Start

### 1. Add the Rust dependency

```toml
[dependencies]
leptos-opsis = { path = "../opsis" }  # or from git

# In your frontend crate:
[features]
hydrate = ["leptos-opsis/hydrate"]

# In your server crate:
[features]
ssr = ["leptos-opsis/ssr"]
```

### 2. Set up CSS

Add opsis as an npm dependency for its pre-compiled CSS:

```json
{
  "dependencies": {
    "@leptos-opsis/styles": "file:../opsis"
  }
}
```

npm's `prepare` script automatically builds `dist/opsis.css` on install. Import it in your Tailwind entry file:

```css
@import "tailwindcss";
@import "tw-animate-css";
@import "shadcn/tailwind.css";

/* Pre-compiled opsis styles — already layered, do NOT wrap in layer() */
@import "@leptos-opsis/styles/dist/opsis.css";

/* Only scan your own app's source files */
@source "../app/src/**/*.rs";

@custom-variant dark (&:is(.dark *));
```

The pre-compiled CSS includes all theme variables, CN classes, and component defaults — no additional setup needed.

#### Alternative: Embedded CSS

For zero-config consumers who don't want a separate CSS file:

```toml
leptos-opsis = { version = "0.1.0", features = ["embedded-css"] }
```

```rust
use leptos_opsis::embedded::OpsisStyles;

view! {
    <OpsisStyles />
    <Router>...</Router>
}
```

Prerequisite: `npm run build` must have been run in the opsis repo first.
Tradeoff: ~430KB of CSS inlined in HTML (gzips to ~50-60KB).

### 3. Add the ThemeProvider

Wrap your app in `ThemeProvider` to enable the theme system:

```rust
use leptos_opsis::theme::ThemeProvider;

view! {
    <ThemeProvider>
        <Router>...</Router>
    </ThemeProvider>
}
```

### 4. Use components

```rust
use leptos_opsis::button::Button;
use leptos_opsis::card::{Card, CardHeader, CardTitle, CardContent};

view! {
    <Card>
        <CardHeader>
            <CardTitle>"Hello"</CardTitle>
        </CardHeader>
        <CardContent>
            <Button>"Click me"</Button>
        </CardContent>
    </Card>
}
```

## Theme System

The theme system manages light/dark mode, base colors, accent colors, and UI styles. All preferences persist to `localStorage` and are applied as CSS classes on `<html>`.

### Built-in options

| Concept | Count | Options | CSS class |
|---|---|---|---|
| **Mode** | 3 | Light, Dark, System | `.dark` on `<html>` |
| **Base color** | 7 | Neutral, Stone, Zinc, Mauve, Olive, Mist, Taupe | `.theme-{name}` |
| **Accent color** | 17 | Amber, Blue, Cyan, Emerald, Fuchsia, Green, Indigo, Lime, Orange, Pink, Purple, Red, Rose, Sky, Teal, Violet, Yellow | `.accent-{name}` |
| **UI style** | 7 | Nova, Mira, Lyra, Maia, Luma, Sera, Vega | `.style-{name}` |

### Theme customizer

Drop in the `ThemeCustomizer` or `ModeToggle` components for a ready-made UI:

```rust
use leptos_opsis::theme::{ThemeCustomizer, ModeToggle};

view! {
    <header>
        <ModeToggle />
        <ThemeCustomizer />
    </header>
}
```

### Custom colors and styles

Register project-specific options that appear alongside the built-in ones:

```rust
use leptos_opsis::theme::{
    ThemeProvider, CustomBaseColorDef, CustomAccentColorDef, CustomUiStyleDef,
};

view! {
    <ThemeProvider
        custom_base_colors=vec![
            CustomBaseColorDef::new("brand", "Brand", "theme-brand"),
        ]
        custom_accent_colors=vec![
            CustomAccentColorDef::new("brand-accent", "Brand Accent", "accent-brand"),
        ]
        custom_styles=vec![
            CustomUiStyleDef::new("corporate", "Corporate", "style-corporate"),
        ]
    >
        {children()}
    </ThemeProvider>
}
```

Each custom option needs a corresponding CSS definition in your app:

**Custom base color** — define all theme CSS variables under `.theme-brand` / `.theme-brand.dark`:
```css
.theme-brand {
  --background: oklch(0.98 0.01 250);
  --foreground: oklch(0.15 0.02 250);
  /* ... all 32 shadcn theme variables ... */
}
.theme-brand.dark {
  --background: oklch(0.15 0.02 250);
  /* ... dark mode overrides ... */
}
```

**Custom accent color** — override the primary/secondary/chart variables under `.accent-brand`:
```css
.accent-brand {
  --primary: oklch(0.55 0.25 250);
  --primary-foreground: oklch(0.98 0.01 250);
  /* ... 11 accent variables ... */
}
.accent-brand.dark { /* ... */ }
```

**Custom UI style** — provide `.cn-*` class overrides scoped under `.style-corporate`:
```css
.style-corporate {
  .cn-button { @apply rounded-none border-2; }
  .cn-card { @apply rounded-none shadow-none border-2; }
  /* ... override any .cn-* classes ... */
}
```

## Feature Flags

| Feature | Activates | Used by |
|---|---|---|
| `hydrate` | Client-side WASM hydration, `web-sys` DOM access | Consumer's frontend crate |
| `ssr` | Server-side rendering, `leptos_axum` | Consumer's server crate |
| `embedded-css` | Inlines pre-compiled CSS via `include_str!` | Zero-config consumers |

## NPM Dependencies

Consumers need the following npm packages for Tailwind CSS integration:

```sh
npm install tailwindcss @tailwindcss/cli tw-animate-css shadcn
```

## License

MIT
