# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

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

### Fixed

- Card rendered a thick border (legacy `border` from `defaults.css` stacked on
  the style's `ring-1`); the border, and the legacy shadow on styles without
  their own, are now reset in `overrides.css`.
