# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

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

### Changed (continued)

- Upstream pinned to `shadcn@4.23.1` (vendored styles, themes, `tailwind.css` and
  `defaults.css` regenerated).
- Base styles now come from shadcn's `bases/base` registry instead of the legacy
  `new-york-v4` TSX: `defaults.css` is structural only and `cn-*` hook classes
  (`cn-font-heading`, `cn-*-logical`, …) and `group/*`
  markers live in the component class constants.
- `sync:defaults` / `sync:components` target `bases/base` and understand
  `useRender` components.

### Fixed

- Card rendered a thick border: the legacy `border`/`shadow-sm` from the old
  new-york defaults stacked on each style's `ring-1`.
- `Field` no longer forces `gap-3` over the style's gap.
- Dropdown submenus were clipped by the parent menu's overflow and invisible; the
  menu content is now `overflow-visible`, and the submenu no longer clips its
  hover bridge, so it stays open while the pointer crosses the gap.
