# Contributing to leptos-opsis

Development guide for working on the opsis component library itself.

## Prerequisites

- **Rust** (stable) with `cargo`
- **Node.js** (v18+) with `npm`

## Setup

```sh
npm install          # Install Tailwind CLI + shadcn dependencies
cargo check          # Verify Rust compiles
```

## Development Workflow

### Building CSS

```sh
npm run build              # Produces crates/leptos-opsis/dist/opsis.css + crates/leptos-opsis/dist/opsis.min.css
npm run build:minified     # Minified only
```

Rebuild after: adding/modifying components, updating CN classes, changing utilities, or running sync.

### Syncing Upstream Styles

Vendored CSS in `crates/leptos-opsis/style/vendored/` comes from the upstream [shadcn-ui/ui](https://github.com/shadcn-ui/ui) repository. Never edit these files manually.

The upstream version is pinned in `scripts/config.json` (e.g. `"ref": "shadcn@4.6.0"`). All sync scripts read this via `scripts/lib/upstream-config.mjs`. To upgrade: change `ref` in `config.json`, then run sync + build.

```sh
npm run sync               # Fetch themes + styles from pinned upstream ref
npm run sync:check         # Dry-run — reports if local files differ from upstream
npm run sync -- --commit <ref>  # Override pinned ref for this run
```

The sync script writes `crates/leptos-opsis/style/vendored/.upstream-sync.json` with the commit SHA and timestamp.

### Syncing Component Defaults

`crates/leptos-opsis/style/defaults.css` provides upstream TSX base classes as CSS fallbacks. It is auto-generated from upstream component source and must be regenerated when upstream changes.

```sh
npm run sync:defaults             # Regenerate defaults.css from upstream TSX
npm run sync:defaults -- --check  # Dry-run — reports if defaults.css is outdated
```

The generated file contains `@apply` directives mapping `data-slot` names to `.cn-*` selectors. It is committed (not gitignored) and imported in `@layer base` before the style files.

### Drift Detection

The drift detector compares opsis Rust constants + defaults.css against upstream TSX classes:

```sh
npm run sync:components            # Full drift report
npm run sync:components --verbose  # Show reasons for acknowledged additions
```

The report shows three categories:
- **Uncovered** — upstream classes not in opsis (real drift, needs attention)
- **Acknowledged** — intentional opsis additions documented in `references/opsis-additions.json`
- **Unexplained** — opsis extras without a manifest entry (should be documented or removed)

When adding opsis-specific classes to a component (e.g., `group/*` markers, structural positioning, custom utilities), add them to `references/opsis-additions.json` with a reason.

### Checking Your Work

```sh
cargo check                      # Default (no features)
cargo check --features hydrate   # With WASM features
cargo check --features ssr       # With SSR features
npm run build                    # Rebuild pre-compiled CSS
npm run sync:check               # Ensure vendored CSS is current
```

## Adding Components

Use the `shadcnui-to-leptos-converter` Copilot skill. Components go in `crates/leptos-opsis/src/<component>.rs` and are registered in `crates/leptos-opsis/src/lib.rs`. After adding a component, rebuild CSS with `npm run build`.

## Adding Icons

Use the `lucide-icons-to-leptos-converter` Copilot skill. Icons go in `crates/leptos-opsis/src/icons.rs` using the `icon!` macro.

## Exploring Upstream shadcn

Use the `shadcn-explorer` Copilot skill to investigate how shadcn implements things, understand the registry/style/base architecture, or find raw GitHub URLs.

## Project Structure

```
Cargo.toml             ← Workspace root (members: leptos-opsis, leptos-opsis-macros, demo)
crates/
  leptos-opsis/          ← Main component library
    src/               ← Leptos components (one file per shadcn/ui component)
      icons.rs         ← Lucide icon system with icon! macro
      theme/           ← Theme system (ThemeProvider, ThemeCustomizer, ModeToggle)
      sidebar/         ← Sidebar layout system
      hooks/           ← Reactive utilities (use_persisted, navigation_guard)
      shell.rs         ← Shell script components (ThemeScript, LoadingBar, etc.)
      lib.rs           ← Module root
    style/
      defaults.css     ← Auto-generated upstream TSX base classes (sync:defaults)
      vendored/        ← Auto-fetched from upstream (never edit)
        style-*.css    ← 7 shadcn style CSS files
        themes.css     ← Generated theme variables (24 themes)
        tailwind.css   ← Custom variants + keyframes
      overrides.css    ← Component-level CN overrides (opsis-owned)
      utilities.css    ← Custom Tailwind utilities
      theme-vars.css   ← Tailwind @theme registration
      opsis.css        ← Source CSS entry-point
      build.css        ← Tailwind build entry-point
    dist/              ← Pre-compiled CSS output
  leptos-opsis-macros/   ← Proc-macro crate (svg_icon!)
demo/                  ← Demo app (workspace member)
scripts/
  config.json          ← Upstream repo + ref pin (read by all sync scripts)
  lib/                   ← Shared modules
    upstream-config.mjs  ← Loads config.json + CLI --commit override
    parse-tsx.mjs        ← Babel-based TSX parser (data-slot → class extraction)
    fetch.mjs            ← Proxy-aware HTTPS client
  sync-upstream.mjs      ← Fetches themes + styles from upstream shadcn
  sync-components.mjs    ← Drift detection (opsis vs upstream)
  generate-defaults.mjs  ← Generates crates/leptos-opsis/style/defaults.css
  add-icon.mjs           ← Adds Lucide icons to crates/leptos-opsis/src/icons.rs
references/
  components.json    ← Component port index (upstream TSX → local .rs + tier)
  opsis-additions.json ← Acknowledged class diffs with reasons
```

## CSS Architecture

**Layer cascade (ascending precedence):**
```
@layer base:  defaults.css  → upstream fallbacks (.cn-X, specificity 0,1,0)
@layer base:  style-*.css   → style overrides (.style-nova .cn-X, specificity 0,2,0)
@layer base:  overrides.css → opsis fixes (.style-nova .cn-X, specificity 0,2,0)
@layer utilities:           → Rust *_BASE constants (structural behavior)
```

| Layer | Owns | Location |
|---|---|---|
| **Defaults** (`.cn-button { @apply ... }`) | Upstream TSX fallbacks | `crates/leptos-opsis/style/defaults.css` (generated) |
| **CN classes** (`.style-nova .cn-button { ... }`) | Style-specific appearance | `crates/leptos-opsis/style/vendored/style-*.css` |
| **Inline Tailwind** (`BUTTON_BASE`) | CN hook + opsis extras | Rust `const` in `crates/leptos-opsis/src/*.rs` |

### File ownership

| File | Owner | Rule |
|---|---|---|
| `crates/leptos-opsis/style/defaults.css` | opsis (generated) | Do not edit. Run `npm run sync:defaults`. |
| `crates/leptos-opsis/style/vendored/*` | upstream (synced) | Never edit. Run `npm run sync`. |
| `crates/leptos-opsis/style/overrides.css` | opsis | Component CN overrides, `opsis-` prefix. |
| `crates/leptos-opsis/style/utilities.css` | opsis | Custom Tailwind utilities. |
| `crates/leptos-opsis/style/opsis.css` | opsis | Source entry-point. |
| `crates/leptos-opsis/dist/opsis.css` | build output | Generated by `npm run build`. |

## Commits & Changelog

Follow [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/):

```
<type>(<scope>): <description>

feat(theme): add Emerald accent color
fix(dialog): prevent backdrop scroll on mobile
docs: update consumer integration guide
feat(theme)!: remove Slate base color  ← breaking change
```

Types: `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`

Update `CHANGELOG.md` ([Keep a Changelog](https://keepachangelog.com/en/1.1.0/)) for any user-visible change. Add entries to the `[Unreleased]` section.

## Feature Flags

| Feature | Activates | Used by |
|---|---|---|
| `hydrate` | Client-side WASM hydration, `web-sys` DOM access | Consumer's frontend crate |
| `ssr` | Server-side rendering, `leptos_axum` | Consumer's server crate |
| `embedded-css` | `include_str!` of compiled CSS for zero-config consumers | Optional |
| `svg-icons` | `svg_icon!` proc macro for compile-time SVG icons | Optional |
