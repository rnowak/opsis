# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- `ButtonType` and `Button` prop `button_type`.
- `hooks::use_window_listener` / `use_event_listener`: listeners removed on cleanup.
- `hooks::use_floating_updates`: open Popover, Tooltip, Select and DropdownMenu
  popups follow their anchor on scroll, resize and size changes.
- Toasts announce through two persistent live regions (polite, and assertive for errors).
- `UiStyle::Rhea` (new upstream style, `.style-rhea`).
- `CustomUiStyleDef::extends(UiStyle)`: a custom style can build on a built-in
  style; `UiStyle::css_classes()` yields both classes.
- `Appearance` (style / base color / accent), `StoredAppearance`,
  `AppearanceRestore`; `parse` on `UiStyle`, `BaseColor` and `AccentColor`
  (`None` for unknown IDs).
- `ThemeState::{appearance, set_appearance, find_style, find_base_color,
  find_accent_color, resolve_stored}`.
- `ThemeProvider` props `initial_appearance` and `restore_appearance`
  (consumer restore policy, run once before anything is persisted).
- `ThemeScript` props `initial_appearance`, `custom_styles`,
  `custom_base_colors`, `custom_accent_colors` and `resolver` (trusted JS
  mirror of `restore_appearance`); `shell::theme_script_js` renders the
  script body. Registered IDs map to their classes; unregistered IDs keep the
  `style-{id}` / `theme-{id}` / `accent-{id}` convention.

### Changed

- `CustomUiStyleDef` has a new `extends` field: build it with
  `CustomUiStyleDef::new(…)` (struct literals no longer compile).
- **Migration:** zoom prevention is now opt-in: `ZoomPreventionScript` and
  `ThemeProvider` default to *off* (only a stored `"true"` enables it) and
  tolerate blocked `localStorage`.
- `ModeToggle` is now a Light / Dark / System menu (built from `Button`,
  `DropdownMenu` and the icon registry) instead of a two-state toggle;
  `CommandItem` without a `value` matches on its text content.
- **Migration:** `Button` now renders `type="button"` by default so it never
  submits a surrounding `<form>`. Use `button_type=ButtonType::Submit` for
  submit buttons.

- **Migration:** `DialogTrigger`/`DialogClose` (and Sheet equivalents) render
  `display: contents` spans, not buttons; wrap a real `Button` as the child.
  `on_open_change` now also receives `true` on open and every close path
  (Cancel, X, overlay, Escape) goes through it, so a veto applies everywhere.
- **Migration:** `Select`/`SelectItem` `disabled` is reactive (`Signal<bool>`);
  inactive `TabsContent` panels render as hidden shells; a persisted `Collapsible`
  renders its default first and restores the stored value after hydration.
- **Migration:** generated ARIA IDs come from `hooks::use_id` (`-s{n}` on the
  server, `-c{n}` in the browser; components adopt server-rendered IDs after
  hydration with `hooks::adopt_rendered_id`) and Tabs IDs are
  `{uid}-tab-{value}`/`{uid}-panel-{value}`; do not rely on the old formats.
  Compound components scope context with `leptos::context::Provider`.
- **Migration:** `use_navigate`, redirects and Back/Forward are not intercepted by
  `NavigationGuard`; Escape closes the topmost opened overlay, and the dropdown
  handles keys only while focus is inside it.
- **Packaging:** the npm package ships `crates/leptos-opsis/src/**/*.rs` so source-CSS
  consumers (`@import "@leptos-opsis/styles/style/opsis.css"`, Tailwind users)
  can scan utility tokens; non-Tailwind users keep `opsis.css`.

- Upstream pinned to `shadcn@4.23.1` (vendored styles, themes, `tailwind.css` and
  `defaults.css` regenerated).
- Base styles now come from shadcn's `bases/base` registry instead of the legacy
  `new-york-v4` TSX: `defaults.css` is structural only and `cn-*` hook classes
  (`cn-font-heading`, `cn-*-logical`, …) and `group/*`
  markers live in the component class constants.
- `sync:defaults` / `sync:components` target `bases/base` and understand
  `useRender` components.

### Fixed

- `hooks::use_id` no longer consumes Leptos's shared hydration counter, which
  shifted resource and Suspense/Transition IDs and panicked hydration of pages
  with tooltips or commands inside suspense content.
- `svg_icon!` keeps nested elements, root `viewBox`/fill/stroke attributes and
  namespaced attributes, rejects `script`/`foreignObject`/`on*`, and reports bad
  input at the invocation span.
- `ThemeProvider` follows OS colour-scheme changes while in System mode.
- Modal focus guard is activation-ordered (Sheet from a Dialog); autofocus is
  scoped to the opened content.
- **Migration:** `hooks::use_auto_focus` now takes a `NodeRef` instead of a CSS selector.
- Callback lifetimes: no blanket change; the disposed-owner paths were the leaked
  listeners and timers fixed above.
- Dropdown keyboard navigation: radio items, per-level items, submenu
  ArrowRight/ArrowLeft, Tab close; outside inputs keep their keys.
- Select registry cleanup, keyboard open and ARIA; Collapsible/Tabs/Dialog
  relationships (`aria-expanded`/`aria-controls`/`inert`).
- README: correct Cargo path (the repo root is a virtual workspace) and CSS
  import specifiers (`@leptos-opsis/styles/opsis.css`, `.../tailwind.css`).
- Window/element listeners (Command, RadioGroup, Dialog, DropdownMenu, Sidebar
  shortcut, Tooltip, click-outside, NavigationGuard) were never detached;
  `drop(WindowListenerHandle)` does not remove them. They are now removed on
  cleanup and late events no longer touch disposed signals.
- Body scroll lock is reference-counted per component instance and restores the
  original inline `overflow`/`padding-right`; a closed Dialog/Sheet/Select no
  longer unlocks a still-open modal.
- Select and Popover Escape handling joins the shared dismiss stack, which is now
  ordered by activation rather than registration.
- Toast timers, Collapsible and theme-transition frame callbacks tolerate owner disposal.
- Typeahead accepts non-ASCII characters (e.g. `å`), cycles on repeated characters
  and cancels its reset timer.
- NavigationGuard compared origins by string prefix; it now compares exactly and
  warns on reload/close while dirty. Programmatic navigation and Back/Forward are not guarded.
- Card rendered a thick border: the legacy `border`/`shadow-sm` from the old
  new-york defaults stacked on each style's `ring-1`.
- `Field` no longer forces `gap-3` over the style's gap.
- Dropdown submenus were clipped by the parent menu's overflow and invisible; the
  menu content is now `overflow-visible`, and the submenu no longer clips its
  hover bridge, so it stays open while the pointer crosses the gap.
