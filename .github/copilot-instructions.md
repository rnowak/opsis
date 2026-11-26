# Project: leptos-opsis

A project-agnostic [shadcn/ui](https://ui.shadcn.com/) component library for [Leptos](https://leptos.dev/) 0.8.x.

*opsis* (ὄψις) — Greek for "sight, appearance, view."

## Crate Structure

```
Cargo.toml             ← Workspace root (members: leptos-opsis, leptos-opsis-macros, demo)
crates/
  leptos-opsis/          ← Main component library
    Cargo.toml
    src/               ← Leptos components (one file per shadcn/ui component)
      icons.rs         ← Lucide icon system with icon! macro
      theme/           ← Theme system (ThemeProvider, ThemeCustomizer, ModeToggle)
      sidebar/         ← Sidebar layout system
      shell.rs         ← Shell script components (ThemeScript, LoadingBar, etc.)
      lib.rs           ← Module root — pub mod for each component
    style/             ← CSS files
      defaults.css     ← Auto-generated upstream TSX base classes (run sync:defaults)
      vendored/        ← Auto-fetched from upstream shadcn (never edit)
        style-*.css    ← shadcn style CSS (fetched verbatim)
        themes.css     ← Theme variables (auto-generated from themes.ts)
        tailwind.css   ← Custom variants + keyframes (fetched verbatim)
        .upstream-sync.json ← Metadata from last sync (commit SHA, timestamps)
      overrides.css    ← Component-level CN overrides (opsis-owned)
      opsis.css        ← Source CSS entry-point — imports vendored + overrides
      theme-vars.css   ← Tailwind @theme registration for CSS variable names
      utilities.css    ← Custom Tailwind utilities (e.g. thin-scrollbar)
      build.css        ← Tailwind build entry point (not imported by consumers)
    dist/              ← Pre-compiled CSS output (consumers import this)
  leptos-opsis-macros/   ← Proc-macro crate (svg_icon! behind svg-icons feature)
    Cargo.toml
    src/lib.rs
demo/                  ← Demo app (workspace member)
scripts/               ← Build and sync scripts
  config.json          ← Upstream repo + ref pin (e.g. shadcn@4.6.0)
  lib/                 ← Shared modules
    upstream-config.mjs ← Loads config.json + CLI --commit override
    parse-tsx.mjs      ← Babel-based TSX parser (data-slot → class extraction)
    fetch.mjs          ← Proxy-aware HTTPS client
  sync-upstream.mjs    ← Fetches themes + styles from shadcn GitHub
  sync-components.mjs  ← Drift detection (compares opsis vs upstream classes)
  generate-defaults.mjs ← Generates crates/leptos-opsis/style/defaults.css from upstream TSX
  add-icon.mjs         ← Adds Lucide icons to crates/leptos-opsis/src/icons.rs from GitHub
references/            ← Structured metadata
  components.json      ← Component port index (upstream TSX → local .rs + tier)
  opsis-additions.json ← Acknowledged class diffs with reasons
```

## Feature Flags

| Feature | Activates | Used by |
|---|---|---|
| `hydrate` | Client-side WASM hydration, `web-sys` DOM access | Consumer's frontend crate |
| `ssr` | Server-side rendering, `leptos_axum` | Consumer's server crate |
| `embedded-css` | Inlines pre-compiled CSS via `include_str!` | Zero-config consumers |
| `svg-icons` | `svg_icon!` proc macro for compile-time SVG icons | Optional |

## Theme System

The theme system supports light/dark/system modes, base colors, accent colors, and UI styles.

### Built-in options

| Concept | Options | CSS class pattern |
|---|---|---|
| **Base colors** (7) | Neutral, Stone, Zinc, Mauve, Olive, Mist, Taupe | `.theme-{name}` on `<html>` (neutral = default, no class) |
| **Accent colors** (17) | Amber, Blue, Cyan, Emerald, Fuchsia, Green, Indigo, Lime, Orange, Pink, Purple, Red, Rose, Sky, Teal, Violet, Yellow | `.accent-{name}` on `<html>` |
| **UI styles** (8) | Nova, Mira, Lyra, Maia, Luma, Sera, Vega, Rhea | `.style-{name}` on `<html>` |

Base colors set all 32 CSS variables. Accent colors overlay 11 variables (primary, secondary, chart-1..5, sidebar-primary). These match the upstream shadcn theme architecture exactly.

### Extensibility

Consumers register custom colors and styles via `ThemeProvider` props:

```rust
use leptos_opsis::theme::{ThemeProvider, CustomBaseColorDef, CustomAccentColorDef, CustomUiStyleDef};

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
```

Custom options appear alongside the built-in shadcn options in the theme customizer dropdown. They use `&'static str` fields so `BaseColor::Custom(def)`, `AccentColor::Custom(def)`, and `UiStyle::Custom(def)` remain `Copy`.

## Upstream Sync

Themes and style CSS are **auto-generated** from the upstream shadcn-ui/ui GitHub repository. Do NOT edit these files by hand:

- `crates/leptos-opsis/style/vendored/themes.css` — generated from `apps/v4/registry/themes.ts` + `base-colors.ts`
- `crates/leptos-opsis/style/vendored/style-*.css` — fetched verbatim from `apps/v4/registry/styles/`
- `crates/leptos-opsis/style/vendored/tailwind.css` — fetched verbatim from `packages/shadcn/src/tailwind.css`

### Version pinning

The upstream version is pinned in `scripts/config.json`:

```json
{ "upstream": { "repo": "shadcn-ui/ui", "ref": "shadcn@4.23.1" } }
```

All sync scripts read this via `scripts/lib/upstream-config.mjs`. To upgrade: change `ref`, then `npm run sync && npm run build`. The `--commit <ref>` CLI flag overrides the pin for one-off checks.

### Commands

```sh
npm run sync                      # Fetch themes + style CSS from upstream
npm run sync:check                # Dry-run — reports if vendored files differ
npm run sync -- --commit <sha>    # Override pinned ref for this run
npm run sync:defaults             # Regenerate defaults.css from upstream TSX
npm run sync:defaults -- --check  # Dry-run — is defaults.css current?
npm run sync:components           # Drift report (opsis vs upstream classes)
```

After syncing, rebuild the pre-compiled CSS: `npm run build`

The sync script writes `crates/leptos-opsis/style/vendored/.upstream-sync.json` with the commit SHA and timestamp for reproducibility.

### What the sync script does NOT generate

These opsis-owned files are maintained manually:
- `crates/leptos-opsis/style/overrides.css` — component-level CN class overrides
- `crates/leptos-opsis/style/utilities.css` — custom Tailwind utilities
- `crates/leptos-opsis/style/theme-vars.css` — `@theme` variable name registration
- `crates/leptos-opsis/style/opsis.css` — source CSS entry-point (imports everything)
- `crates/leptos-opsis/style/build.css` — Tailwind build entry-point

### Extra theme variables

Opsis adds variables from upstream's `globals.css` that aren't in per-theme data:
`--destructive-foreground`, `--surface`, `--surface-foreground`, `--code`, `--code-foreground`,
`--code-highlight`, `--code-number`, `--selection`, `--selection-foreground`.
These are appended to the neutral default (`:root`/`.dark`) block by the sync script.

## CSS Architecture

### CN class split rule

| Layer | Owns | Lives in |
|---|---|---|
| **Defaults** (`defaults.css`) | Upstream TSX base classes as fallback | `crates/leptos-opsis/style/defaults.css` (auto-generated) |
| **CN classes** (`cn-badge`, `cn-button-variant-*`) | Style-specific overrides (colors, borders, radii per style) | `crates/leptos-opsis/style/vendored/style-*.css` |
| **Inline Tailwind** (`BADGE_BASE`, `BUTTON_BASE`) | Component hook (`cn-*`) + opsis-specific structural additions | Rust `const` in `crates/leptos-opsis/src/*.rs` |

**Layer cascade (ascending precedence):**
```
@layer base:  defaults.css  → upstream fallbacks (.cn-X, specificity 0,1,0)
@layer base:  style-*.css   → style overrides (.style-nova .cn-X, specificity 0,2,0)
@layer base:  overrides.css → opsis fixes (.style-nova .cn-X, specificity 0,2,0)
@layer utilities:           → Rust *_BASE constants (HTML-only markers, opsis extras)
```

### CSS file ownership

| File | Owned by | Rule |
|---|---|---|
| `crates/leptos-opsis/style/defaults.css` | opsis (generated) | **Do not edit.** Run `npm run sync:defaults` to regenerate from upstream TSX. |
| `crates/leptos-opsis/style/vendored/style-*.css` | shadcn (synced) | **Never edit.** Run `npm run sync` to update. |
| `crates/leptos-opsis/style/vendored/themes.css` | shadcn (generated) | **Never edit.** Run `npm run sync` to regenerate. |
| `crates/leptos-opsis/style/vendored/tailwind.css` | shadcn (synced) | **Never edit.** Custom variants + keyframes. Run `npm run sync` to update. |
| `crates/leptos-opsis/style/overrides.css` | opsis | Component-level CN overrides. Uses `opsis-` prefix for custom classes. |
| `crates/leptos-opsis/style/utilities.css` | opsis | Custom Tailwind utilities used by components (e.g. `thin-scrollbar`). |
| `crates/leptos-opsis/style/theme-vars.css` | opsis | Minimal `@theme` registration for build — variable names only, no values. |
| `crates/leptos-opsis/style/build.css` | opsis | Tailwind entry point for pre-compilation. Not imported by consumers. |
| `crates/leptos-opsis/style/opsis.css` | opsis | Source CSS entry-point (defaults + CN + overrides + themes). Used by `build.css`. |
| `crates/leptos-opsis/dist/opsis.css` | build output | **Pre-compiled CSS** — this is what consumers import. |

## Pre-compiled CSS Build

Opsis ships a pre-compiled `crates/leptos-opsis/dist/opsis.css` that contains all CN classes (with `@apply` resolved), all utility classes used by opsis components, and custom utilities — ready to import without Tailwind processing.

```sh
npm install              # Install Tailwind CLI + shadcn deps (first time)
npm run build            # Produces crates/leptos-opsis/dist/opsis.css + crates/leptos-opsis/dist/opsis.min.css
```

**Rebuild after:** adding/modifying components, updating CN classes, changing utilities, running sync.

## Adding Components

Use the `shadcnui-to-leptos-converter` skill. Components go in `crates/leptos-opsis/src/<component>.rs` and are registered in `crates/leptos-opsis/src/lib.rs`. After adding a component, rebuild the pre-compiled CSS.

## Adding Icons

Use `node scripts/add-icon.mjs <name>` or the `lucide-icons-to-leptos-converter` skill. Icons go in `crates/leptos-opsis/src/icons.rs` using the `icon!` macro.

## Exploring Upstream shadcn

Use the `shadcn-explorer` skill to investigate how shadcn implements components, understand the registry/style/base architecture, or find raw GitHub URLs for upstream resources.

## Verifying

```sh
cargo check              # Default (no features)
cargo check -p leptos-opsis     # Explicit
cargo check --features hydrate  # With WASM features
npm run build            # Rebuild pre-compiled CSS after changes
npm run sync:check       # Verify CSS matches upstream
```

## Consumer Integration

Two options for getting opsis styles into your app:

### Option 1: CSS import via npm (recommended)

Add opsis as an npm dependency for its pre-compiled CSS:

```json
// package.json — local dev:
"@leptos-opsis/styles": "file:../opsis"
// or published:
"@leptos-opsis/styles": "^0.1.0"
// or git:
"@leptos-opsis/styles": "github:org/opsis"
```

npm's `prepare` script automatically builds `crates/leptos-opsis/dist/opsis.css` on install. Then import it:

```css
@import "tailwindcss";
@import "tw-animate-css";
@import "@leptos-opsis/styles/tailwind.css";

/* Pre-compiled opsis styles — already has @layer structure, do NOT wrap in layer() */
@import "@leptos-opsis/styles/opsis.css";

/* Only scan your own app's source files */
@source "../app/src/**/*.rs";

@custom-variant dark (&:is(.dark *));
```

**Tailwind v4 apps** should prefer a single compilation of the source CSS (`@leptos-opsis/styles/style/theme-vars.css` and `style/opsis.css`, scanning the shipped `src/**/*.rs`) to avoid duplicate preflight/theme layers; keep `opsis.css` for non-Tailwind consumers.

### Option 2: Embedded CSS (feature flag)

For zero-config consumers who don't want a separate CSS file. Enable the `embedded-css` feature:

```toml
leptos-opsis = { version = "0.1.0", features = ["embedded-css"] }
```

Then add the component to your app shell:

```rust
use leptos_opsis::embedded::OpsisStyles;

view! {
    <OpsisStyles />
    <Router>...</Router>
}
```

**Prerequisite:** `npm run build` must have been run in the opsis repo first (the feature uses `include_str!` on `crates/leptos-opsis/dist/opsis.min.css`).

**Tradeoff:** ~430KB of CSS is inlined in the HTML rather than served as a separate cacheable file. Gzips to ~50-60KB on the wire.

### Theme variables (both options)

The consumer must define shadcn theme CSS variables (`:root` + `.dark` blocks) — opsis's compiled CSS references them via `var(--primary)`, `var(--background)`, etc.

## Commits & Changelog

This project follows [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/) and maintains a [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) file.

### Commit messages

Format: `<type>(<scope>): <description>`

Types: `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`

Breaking changes use `!` suffix: `feat(theme)!: remove Slate base color`

### CHANGELOG.md

Maintain `CHANGELOG.md` at the repo root. Group changes under:
- **Added** — new features
- **Changed** — changes to existing functionality
- **Deprecated** — soon-to-be removed features
- **Removed** — removed features
- **Fixed** — bug fixes
- **Security** — vulnerability fixes

Update the `[Unreleased]` section as part of any user-visible change.

## WASM / Leptos Gotchas

### No Mutex in WASM

WASM is single-threaded. `std::sync::Mutex` compiles but **panics at runtime** if you accidentally re-enter (common in closures). Use `thread_local!` + `RefCell` for all mutable shared state:

```rust
thread_local! {
    static DISMISS_STACK: RefCell<Vec<Rc<dyn Fn()>>> = RefCell::new(Vec::new());
}

// Usage:
DISMISS_STACK.with_borrow_mut(|stack| stack.push(handler));
```

### Disposed signal safety

Window-level event listeners outlive the component that created them. Signals may be disposed by the time the listener fires. Always use:

```rust
// Reading — returns None/Err if disposed:
signal.try_get_untracked().unwrap_or(default)

// Writing — silently fails if disposed:
let _ = signal.try_set(value);
```

Never use `.get()` or `.set()` in window listeners — they panic on disposed signals.

### `window_event_listener` cleanup

`WindowListenerHandle` has **no `Drop` impl** — dropping it leaves the listener attached. Call `.remove()` in `on_cleanup`, or use the `hooks::use_window_listener` helper (and `use_event_listener` for element/capture listeners):

```rust
use_window_listener(ev::keydown, move |e| { ... });
// or manually:
let handle = window_event_listener(ev::keydown, move |e| { ... });
on_cleanup(move || handle.remove());
```

### CSS containing block — `position: fixed` inside transforms

`position: fixed` becomes relative to an ancestor if that ancestor has **any** of these properties set to a value ≠ `none`:
- `transform`, `translate`, `rotate`, `scale`, `perspective`, `filter`, `backdrop-filter`

**Critical:** Even zero values like `translate: 0px 0px` or `transform: translateX(0)` create a containing block. Only the literal value `none` avoids it.

Tailwind v4's `translate-x-0` produces `translate: 0px 0px` (NOT `none`). Use `[translate:none]` instead.

This affects: Dialogs, Sheets, and any container that hosts floating elements (Select popups, Dropdown menus, Popovers) as descendants.

### Focus trap architecture (stacked overlays)

Dialogs/Sheets need a **two-layer** focus trap:
1. `on:keydown` on the content — handles Tab/Shift+Tab cycling at first/last boundaries
2. `window_event_listener(focusin)` — catches focus escaping entirely (e.g. programmatic focus, browser quirks)

For **stacked** modals (Dialog, Sheet), use `hooks::use_modal_focus_guard(open, content_ref)`: it keeps an activation-ordered stack so only the **topmost opened** modal redirects stray focus. Do not pick the last/first DOM match. `use_auto_focus` takes a content `NodeRef` (never a document-wide selector).

### Trunk dev server — stale WASM

Trunk's file watcher often **does not detect changes** in a parent library crate (only watches the demo crate's `src/`). When modifying opsis source:

```sh
# Stop trunk, wipe build cache, restart:
rm -rf demo/dist && trunk serve --port 3101
```

Also: browsers may cache old `.wasm` files even after trunk rebuilds. Hard-refresh or disable cache in DevTools.

### Floating positioning inside transformed ancestors

When computing popup positions with `getBoundingClientRect()`, if a CSS containing block exists between the popup and the viewport, the popup's `top`/`left` must be **relative to that ancestor**, not the viewport.

Use `find_containing_block()` (in `crates/leptos-opsis/src/hooks/use_floating.rs`) to walk up the DOM and check all 7 containing-block-creating properties. Subtract the ancestor's rect from the computed position.

Popups must also stay anchored while open: call `hooks::use_floating_updates(open, anchor_fn, content_fn)` and `tick.track()` inside the position closure; it re-runs on scroll, resize and ResizeObserver changes.

### IDs

Generate ARIA IDs with `hooks::use_id`, never module-level counters. Server (`-s{n}`) and browser (`-c{n}`) IDs differ, because suspense content renders in a different order on each side. Where client code pairs an ID with server-rendered markup (`aria-describedby` set from an effect, IDs read back from the DOM), adopt the rendered ID once mounted with `hooks::adopt_rendered_id` (Tooltip, CommandItem). Never call Leptos's `SharedContext::next_id()` from a component: resources and Suspense/Transition boundaries number themselves from that counter, and consuming it shifts their IDs and panics hydration ("expected a marker node").
