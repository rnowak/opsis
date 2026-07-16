---
name: lucide-icons-to-leptos-converter
description: "Add Lucide icons to the project's icon registry. Use when: adding a new icon, using an icon in a component or demo, referencing a Lucide icon by name."
argument-hint: 'Lucide icon name(s) in kebab-case (e.g. "chevron-down", "circle-check")'
---

# Lucide Icons → Leptos

Add [Lucide](https://lucide.dev/icons/) icons as typed Leptos components in `crates/leptos-opsis/src/icons.rs`.

## Usage

```sh
node scripts/add-icon.mjs <name> [name...]
```

The script fetches each SVG from the Lucide GitHub repo, extracts inner elements, converts to PascalCase + `Icon` suffix, and inserts an `icon!()` macro call into `crates/leptos-opsis/src/icons.rs`. Skips icons that already exist.

```sh
# Single icon
node scripts/add-icon.mjs chevron-down

# Multiple icons
node scripts/add-icon.mjs copy clipboard-list loader-2
```

After adding, verify: `cargo check -p opsis`

## Finding Icon Names

Search at https://lucide.dev/icons/ by keyword, or browse `https://github.com/lucide-icons/lucide/tree/main/icons` (each file is `{name}.svg`).

## Icon Props

All icons share these props via the `icon!` macro and `Icon` wrapper:

| Prop | Type | Default | Description |
|---|---|---|---|
| `size` | `u16` | `16` | Width and height in px |
| `class` | `String` | `""` | Extra CSS classes on the `<svg>` |
| `stroke` | `String` | `"currentColor"` | SVG stroke color |
| `stroke_width` | `f64` | `2.0` | Stroke width in viewBox units |
| `absolute_stroke_width` | `bool` | `false` | Size-independent stroke thickness |

## Examples

```rust
<ChevronDownIcon/>
<ChevronDownIcon size=24 class="text-muted-foreground"/>
<LoaderCircleIcon class="animate-spin"/>
<Button><PlusIcon/>"Add"</Button>
```
