---
name: shadcnui-to-leptos-converter
description: 'Convert shadcn/ui React components to Leptos (Rust) with Tailwind CSS. Fetches upstream source, extracts classes, produces idiomatic Leptos using the three-layer CN architecture.'
argument-hint: 'shadcn/ui component name (e.g. "button", "card", "dialog")'
---

# shadcn/ui → Leptos Converter

Convert shadcn/ui React components into Leptos (Rust) components using the same Tailwind classes. No JavaScript runtime.

> **Core principle:** Output must be **idiomatic Leptos/Rust**. shadcn is the *visual* reference — copy Tailwind classes verbatim — but architecture, props, state, and composition must follow Leptos conventions. Never transliterate React patterns.

## Three-Layer CSS Architecture

Each element's styling comes from three layers (ascending precedence):

| Layer | Source | Editable? |
|---|---|---|
| `crates/leptos-opsis/style/defaults.css` | Auto-generated from upstream TSX (`npm run sync:defaults`) | No |
| `crates/leptos-opsis/style/vendored/style-*.css` | 7 vendored styles from shadcn (Nova, Mira, Lyra, Maia, Luma, Sera, Vega) | No |
| `crates/leptos-opsis/style/overrides.css` | Opsis-owned CN additions and cross-style fixes | Yes (`opsis-` prefix) |

The Rust constant hooks into this via `cn-{slot}`:

```rust
const BADGE_BASE: &str = "cn-badge"; // hooks into all three CSS layers
```

**What goes in the Rust constant:**
1. `cn-{slot}` — always first (the styling hook)
2. Upstream classes NOT in defaults.css (e.g. `peer`, `group/*` markers that can't be `@apply`'d)
3. Opsis-specific additions (must be in `references/opsis-additions.json`)

**Most constants are just `"cn-{slot}"`** — extra inline classes are the exception.

**Variant classes** use `cn-{component}-variant-{name}` — defined in style CSS, never inlined.

**`data-slot` attribute:** Every element must have `data-slot="{slot}"` matching its `cn-{slot}` class. This is shadcn's convention for CSS targeting and script extraction.

**Vendored files** (`crates/leptos-opsis/style/vendored/`) are never edited. Custom additions go in `crates/leptos-opsis/style/overrides.css` with `opsis-` prefix.

## Conversion Procedure

### Step 1: Fetch upstream source

The upstream version is pinned in `scripts/config.json`. Fetch the component source from GitHub using the pinned ref:

```
https://raw.githubusercontent.com/shadcn-ui/ui/<ref>/apps/v4/registry/bases/base/ui/<component>.tsx
```

Also fetch the docs page for usage context: `https://ui.shadcn.com/docs/components/<component>`

### Step 2: Extract classes

From the React source, identify:
1. **Base classes** — first arg to `cva()` or static className (always applied)
2. **Variant classes** — inside `cva()` `variants` object
3. **Size classes** — inside `variants.size`
4. **Default variants** — `defaultVariants` → `#[derive(Default)]` on the Rust enum

**Copy class strings exactly.** Never paraphrase or simplify.

For each sub-element with a `data-slot`, create a Rust constant starting with `cn-{slot}`. Run `npm run sync:components` to check for uncovered classes — add structural ones (e.g. `peer`, `group/*`) to the constant. Use CN variant classes (`cn-*-variant-*`) directly — don't inline variant appearance. Document opsis-specific additions in `references/opsis-additions.json`.

### Step 3: Create Rust enums

Map each variant group to a `#[derive(Default, Clone, Copy, PartialEq)]` enum. Each gets a `classes(&self) -> &'static str` returning the CN variant class name:

```rust
#[derive(Default, Clone, Copy, PartialEq)]
pub enum ButtonVariant {
    #[default]
    Default,
    Destructive,
    Outline,
}

impl ButtonVariant {
    pub fn classes(&self) -> &'static str {
        match self {
            Self::Default => "cn-button-variant-default",
            Self::Destructive => "cn-button-variant-destructive",
            Self::Outline => "cn-button-variant-outline",
        }
    }
}
```

### Step 4: Create Leptos component

**React → Leptos prop mapping:**

| React | Leptos |
|---|---|
| `variant = "default"` | `#[prop(optional)] variant: ButtonVariant` |
| `className` | `#[prop(optional, into)] class: String` |
| `children` | `children: Children` (single use) or `ChildrenFn` (multi-use) |
| `{children}` in map/loop | `ChildrenFragment` — iterate `.nodes` |
| Render props | `render_icon: F where F: Fn() -> IV, IV: IntoView` |
| `asChild` / `Slot` | Not needed — use `element` prop or `<A>` for links |
| `...props` (spread) | `{..attrs}` in `view!` or `AttributeInterceptor` |
| `useState` | `signal()` or `RwSignal::new()` |
| `useContext` | `use_context::<T>()` / `provide_context(value)` |
| Reactive prop | `#[prop(into)] value: Signal<T>` — accepts any signal type |

**Component template:**

```rust
use leptos::prelude::*;

const BASE: &str = "cn-component";

#[component]
pub fn ComponentName(
    #[prop(optional)] variant: ComponentVariant,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let classes = format!("{} {} {}", BASE, variant.classes(), class);
    view! {
        <div data-slot="component" class=classes>
            {children()}
        </div>
    }
}
```

### Step 5: Register module

Add `pub mod <component>;` to `crates/leptos-opsis/src/lib.rs`.

### Step 6: Verify

1. `cargo check -p opsis`
2. `npm run build` — rebuild pre-compiled CSS
3. `npm run sync:components` — check for drift (aim for 0)

### Step 7: Register in references

1. Add entry to `references/components.json` (upstream TSX name → local .rs path + tier). Scripts load component maps from this file.
2. `npm run sync:defaults` — regenerate defaults.css with new slots.
3. `npm run sync:components` — verify alignment. Add unexplained additions to `references/opsis-additions.json`.

## Component Complexity Tiers

**Tier 1 — Pure presentation:** Button, Badge, Card, Input, Textarea, Label, Skeleton, Alert, Avatar, Separator, Table, Progress, Breadcrumb. Just HTML + Tailwind classes.

**Tier 2 — Client-side state:** Dialog, Accordion, Tabs, Collapsible, Switch, Checkbox, Toggle, Sheet. Need `RwSignal<bool>` for open/closed state (`signal()` replaces `useState`).

**Tier 3 — Floating/positioning:** Dropdown Menu, Popover, Tooltip, Select, Combobox. Use `web_sys` + `getBoundingClientRect()` via `crates/leptos-opsis/src/hooks/use_floating.rs` (12 placements, auto-flip, containing block detection).

## Naming Conventions

| Convention | Pattern |
|---|---|
| File | `crates/leptos-opsis/src/<component>.rs` (underscores: `dropdown_menu.rs`) |
| Component | PascalCase (`DropdownMenu`) |
| Variant enum | `<Component>Variant` |
| Size enum | `<Component>Size` |
| Base const | `<COMPONENT>_BASE` or `BASE` if unambiguous |

## Key Patterns

### Compound components

All sub-components in one file. Each gets its own `cn-{slot}` constant and `data-slot`:

```rust
const CARD_BASE: &str = "cn-card";
const CARD_HEADER_BASE: &str = "cn-card-header";

#[component]
pub fn Card(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", CARD_BASE, class);
    view! { <div data-slot="card" class=classes>{children()}</div> }
}
```

### `#[slot]` vs `Children`

Use plain `Children` for compound components where the parent wraps everything in one container (shadcn convention — sub-components self-identify via `data-slot`). Use `#[slot]` only when the parent must route children to **different DOM locations** (e.g. Dialog: trigger outside overlay, content inside).

### Focus-on-hover for CN styles

CN classes style interactive states with `focus:` not `hover:`, because Radix programmatically moves focus on pointer hover. Replicate in Leptos:

```rust
view! {
    <div
        role="menuitem"
        tabindex="-1"
        on:pointerenter=move |ev: web_sys::PointerEvent| {
            if let Some(el) = ev.current_target() {
                let _ = el.unchecked_ref::<web_sys::HtmlElement>().focus();
            }
        }
        on:pointerleave=move |ev: web_sys::PointerEvent| {
            if let Some(el) = ev.current_target() {
                let _ = el.unchecked_ref::<web_sys::HtmlElement>().blur();
            }
        }
    />
}
```

Applies to: dropdown/context menu items, menubar items, combobox/command items. Needs `tabindex="-1"`. Don't duplicate `focus:` styles as `hover:` — the CN classes include nuanced focus states that would be fragile to replicate.

### Dark mode

Copy `dark:` prefixed classes as-is. They work automatically via `@custom-variant dark (&:is(.dark *))` when the ThemeProvider toggles the `dark` class on `<html>`.

## Anti-patterns

- **Don't paraphrase classes.** Copy verbatim from shadcn source.
- **Don't duplicate CSS-layer classes.** Rust constants should only have `cn-{slot}` + classes not in defaults.css/style CSS. Run `sync:components` to verify.
- **Don't use `cn()`/`clsx()`.** Use `format!()` for class assembly.
- **Don't add React patterns.** No `asChild`, `forwardRef`, `useCallback`, `useRef`, `useEffect`, `useState`. Use Leptos equivalents.
- **Don't transliterate React.** Use proper Rust ownership, `move` closures, `Send + Sync` bounds, `#[prop(into)]` with `Signal<T>`.
- **Don't invent variants.** Only add what exists upstream. Users extend via `class` prop.
- **Don't forget `data-slot`.** Every element needs it, matching its `cn-{slot}` class.

## Idiomatic Leptos

### Components & props

- Components are **setup functions** — run once to build the reactive graph, not on every render.
- `#[prop(optional)]` defaults to `Default::default()`. `#[prop(default = val)]` for specific defaults.
- `#[prop(into)]` + `Signal<T>` accepts `ReadSignal`, `RwSignal`, `Memo`, or `Signal::derive(closure)`.
- Generic props (`impl Fn() -> T + Send + Sync + 'static`) when `Signal<T>` is too restrictive.
- Always include `#[prop(optional, into)] class: String` on every component (consumer escape hatch).

### Children & composition

- `Children` — `Box<dyn FnOnce() -> AnyView>`, called once. Standard for wrappers.
- `ChildrenFn` — multi-call (e.g. inside `<For/>`). `ChildrenFragment` — iterate `.nodes`.
- Render props for multiple slots: `render_prop: F where F: Fn() -> IV, IV: IntoView`.
- `#[slot]` for multi-location routing; plain `Children` for single-container compounds.

### Reactivity in views

- `{signal}` subscribes reactively; `{signal.get()}` captures snapshot.
- Derived values: `{move || signal.get() * 2}`.
- Conditional: `<Show when=move || cond()>` or `{move || if cond() { "A" } else { "B" }}`.
- Mixed types in branches: `.into_any()` on each, or `Either`/`EitherOf3`.
- Dynamic lists: `<For each=... key=... let(item)>`.

### Feature gating

- `#[cfg(feature = "hydrate")]` — gate all `web_sys`/`wasm_bindgen`/DOM access.
- `#[cfg(feature = "ssr")]` — gate server-only code.
- Event listeners and signals work on both client and server — only raw DOM access needs gating.

### WASM constraints

- **No `std::sync::Mutex`** — panics on re-entry in WASM closures. Use `thread_local! { RefCell<T> }`.
- **Disposed signals** — window listeners outlive components. Use `try_get_untracked()` / `try_set()`, never `.get()` / `.set()`.
- **`window_event_listener` cleanup** — `WindowListenerHandle` has no `Drop`; call `handle.remove()` in `on_cleanup` or use `hooks::use_window_listener`.

### CSS containing block

`position: fixed` becomes relative to any ancestor with `transform`/`translate`/`rotate`/`scale`/`perspective`/`filter`/`backdrop-filter` ≠ `none`. Even `translate: 0px 0px` (Tailwind's `translate-x-0`) triggers this — use `[translate:none]`. Affects Dialogs/Sheets hosting floating popups.
