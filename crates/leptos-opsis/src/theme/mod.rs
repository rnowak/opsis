mod customizer;

pub use customizer::*;

use leptos::prelude::*;
#[cfg(feature = "hydrate")]
use wasm_bindgen::JsCast;

/// The three theme modes, matching shadcn's convention.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Theme {
    Light,
    Dark,
    System,
}

impl Theme {
    #[allow(dead_code)]
    fn as_str(&self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
            Self::System => "system",
        }
    }

    pub fn as_str_label(&self) -> &'static str {
        match self {
            Self::Light => "Light",
            Self::Dark => "Dark",
            Self::System => "System",
        }
    }

    #[allow(dead_code)]
    fn from_str(s: &str) -> Self {
        match s {
            "light" => Self::Light,
            "dark" => Self::Dark,
            _ => Self::System,
        }
    }
}

// ── Custom definitions ──────────────────────────────────────────────────

/// Definition for a consumer-provided base color.
/// Uses `&'static str` so the whole type is `Copy`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CustomBaseColorDef {
    pub id: &'static str,
    pub label: &'static str,
    pub css_class: &'static str,
}

impl CustomBaseColorDef {
    pub const fn new(id: &'static str, label: &'static str, css_class: &'static str) -> Self {
        Self {
            id,
            label,
            css_class,
        }
    }
}

/// Definition for a consumer-provided accent color.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CustomAccentColorDef {
    pub id: &'static str,
    pub label: &'static str,
    pub css_class: &'static str,
}

impl CustomAccentColorDef {
    pub const fn new(id: &'static str, label: &'static str, css_class: &'static str) -> Self {
        Self {
            id,
            label,
            css_class,
        }
    }
}

/// Definition for a consumer-provided UI style.
///
/// The consumer creates a CSS file with `.style-<css_class>` scoping their
/// `.cn-*` overrides, imports it alongside opsis styles, and registers the
/// style via [`ThemeProvider`]'s `custom_styles` prop.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CustomUiStyleDef {
    pub id: &'static str,
    pub label: &'static str,
    pub css_class: &'static str,
}

impl CustomUiStyleDef {
    pub const fn new(id: &'static str, label: &'static str, css_class: &'static str) -> Self {
        Self {
            id,
            label,
            css_class,
        }
    }
}

// ── BaseColor ───────────────────────────────────────────────────────────

/// Color theme (base color palette), matching shadcn's available themes.
/// Use `Custom(CustomBaseColorDef)` to register project-specific colors.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BaseColor {
    Neutral,
    Stone,
    Zinc,
    Mauve,
    Olive,
    Mist,
    Taupe,
    Custom(CustomBaseColorDef),
}

impl BaseColor {
    /// Built-in base colors (shadcn defaults).
    pub const BUILTIN: &[BaseColor] = &[
        Self::Neutral,
        Self::Stone,
        Self::Zinc,
        Self::Mauve,
        Self::Olive,
        Self::Mist,
        Self::Taupe,
    ];

    /// Alias for `BUILTIN` — all built-in base colors.
    pub const ALL: &[BaseColor] = Self::BUILTIN;

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Neutral => "neutral",
            Self::Stone => "stone",
            Self::Zinc => "zinc",
            Self::Mauve => "mauve",
            Self::Olive => "olive",
            Self::Mist => "mist",
            Self::Taupe => "taupe",
            Self::Custom(def) => def.id,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Neutral => "Neutral",
            Self::Stone => "Stone",
            Self::Zinc => "Zinc",
            Self::Mauve => "Mauve",
            Self::Olive => "Olive",
            Self::Mist => "Mist",
            Self::Taupe => "Taupe",
            Self::Custom(def) => def.label,
        }
    }

    /// CSS class applied to `<html>` to activate this theme.
    /// Neutral has no class (it's the default in `:root`).
    pub fn css_class(&self) -> Option<&'static str> {
        match self {
            Self::Neutral => None,
            Self::Stone => Some("theme-stone"),
            Self::Zinc => Some("theme-zinc"),
            Self::Mauve => Some("theme-mauve"),
            Self::Olive => Some("theme-olive"),
            Self::Mist => Some("theme-mist"),
            Self::Taupe => Some("theme-taupe"),
            Self::Custom(def) => Some(def.css_class),
        }
    }

    #[allow(dead_code)]
    fn from_str_with_custom(s: &str, custom: &[CustomBaseColorDef]) -> Self {
        match s {
            "stone" => Self::Stone,
            "zinc" => Self::Zinc,
            "mauve" => Self::Mauve,
            "olive" => Self::Olive,
            "mist" => Self::Mist,
            "taupe" => Self::Taupe,
            other => {
                if let Some(def) = custom.iter().find(|d| d.id == other) {
                    Self::Custom(*def)
                } else {
                    Self::Neutral
                }
            }
        }
    }
}

#[allow(dead_code)]
const STORAGE_KEY: &str = "ui-theme";
#[allow(dead_code)]
const BASE_STORAGE_KEY: &str = "ui-base-color";
#[allow(dead_code)]
const ACCENT_STORAGE_KEY: &str = "ui-accent-color";
#[allow(dead_code)]
const STYLE_STORAGE_KEY: &str = "ui-style";
#[allow(dead_code)]
const ZOOM_PREVENTION_KEY: &str = "ui-zoom-prevention";

/// Component style (design language). Each style has its own `.cn-*` definitions
/// in a separate CSS file, scoped under `.style-<name>` on `<html>`.
/// Use `Custom(CustomUiStyleDef)` to register project-specific styles.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UiStyle {
    Nova,
    Mira,
    Lyra,
    Maia,
    Luma,
    Sera,
    Vega,
    Custom(CustomUiStyleDef),
}

impl UiStyle {
    /// Built-in styles (shadcn defaults).
    pub const BUILTIN: &[UiStyle] = &[
        Self::Nova,
        Self::Mira,
        Self::Lyra,
        Self::Maia,
        Self::Luma,
        Self::Sera,
        Self::Vega,
    ];

    /// Alias for `BUILTIN` — all built-in styles.
    pub const ALL: &[UiStyle] = Self::BUILTIN;

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Nova => "nova",
            Self::Mira => "mira",
            Self::Lyra => "lyra",
            Self::Maia => "maia",
            Self::Luma => "luma",
            Self::Sera => "sera",
            Self::Vega => "vega",
            Self::Custom(def) => def.id,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Nova => "Nova",
            Self::Mira => "Mira",
            Self::Lyra => "Lyra",
            Self::Maia => "Maia",
            Self::Luma => "Luma",
            Self::Sera => "Sera",
            Self::Vega => "Vega",
            Self::Custom(def) => def.label,
        }
    }

    pub fn css_class(&self) -> &'static str {
        match self {
            Self::Nova => "style-nova",
            Self::Mira => "style-mira",
            Self::Lyra => "style-lyra",
            Self::Maia => "style-maia",
            Self::Luma => "style-luma",
            Self::Sera => "style-sera",
            Self::Vega => "style-vega",
            Self::Custom(def) => def.css_class,
        }
    }

    #[allow(dead_code)]
    fn from_str_with_custom(s: &str, custom: &[CustomUiStyleDef]) -> Self {
        match s {
            "nova" => Self::Nova,
            "mira" => Self::Mira,
            "lyra" => Self::Lyra,
            "maia" => Self::Maia,
            "luma" => Self::Luma,
            "sera" => Self::Sera,
            "vega" => Self::Vega,
            other => {
                if let Some(def) = custom.iter().find(|d| d.id == other) {
                    Self::Custom(*def)
                } else {
                    Self::Nova
                }
            }
        }
    }
}

// ── AccentColor ─────────────────────────────────────────────────────────

/// Accent color (primary / secondary / chart overrides), matching shadcn's theme colors.
/// Use `Custom(CustomAccentColorDef)` to register project-specific accents.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AccentColor {
    Default,
    Amber,
    Blue,
    Cyan,
    Emerald,
    Fuchsia,
    Green,
    Indigo,
    Lime,
    Orange,
    Pink,
    Purple,
    Red,
    Rose,
    Sky,
    Teal,
    Violet,
    Yellow,
    Custom(CustomAccentColorDef),
}

impl AccentColor {
    /// Built-in accent colors (shadcn defaults).
    pub const BUILTIN: &[AccentColor] = &[
        Self::Default,
        Self::Amber,
        Self::Blue,
        Self::Cyan,
        Self::Emerald,
        Self::Fuchsia,
        Self::Green,
        Self::Indigo,
        Self::Lime,
        Self::Orange,
        Self::Pink,
        Self::Purple,
        Self::Red,
        Self::Rose,
        Self::Sky,
        Self::Teal,
        Self::Violet,
        Self::Yellow,
    ];

    /// Alias for `BUILTIN` — all built-in accent colors.
    pub const ALL: &[AccentColor] = Self::BUILTIN;

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Amber => "amber",
            Self::Blue => "blue",
            Self::Cyan => "cyan",
            Self::Emerald => "emerald",
            Self::Fuchsia => "fuchsia",
            Self::Green => "green",
            Self::Indigo => "indigo",
            Self::Lime => "lime",
            Self::Orange => "orange",
            Self::Pink => "pink",
            Self::Purple => "purple",
            Self::Red => "red",
            Self::Rose => "rose",
            Self::Sky => "sky",
            Self::Teal => "teal",
            Self::Violet => "violet",
            Self::Yellow => "yellow",
            Self::Custom(def) => def.id,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Default => "Default",
            Self::Amber => "Amber",
            Self::Blue => "Blue",
            Self::Cyan => "Cyan",
            Self::Emerald => "Emerald",
            Self::Fuchsia => "Fuchsia",
            Self::Green => "Green",
            Self::Indigo => "Indigo",
            Self::Lime => "Lime",
            Self::Orange => "Orange",
            Self::Pink => "Pink",
            Self::Purple => "Purple",
            Self::Red => "Red",
            Self::Rose => "Rose",
            Self::Sky => "Sky",
            Self::Teal => "Teal",
            Self::Violet => "Violet",
            Self::Yellow => "Yellow",
            Self::Custom(def) => def.label,
        }
    }

    /// CSS class applied to `<html>` to activate this accent.
    /// Default has no class (uses the base color's primary).
    pub fn css_class(&self) -> Option<&'static str> {
        match self {
            Self::Default => None,
            Self::Amber => Some("accent-amber"),
            Self::Blue => Some("accent-blue"),
            Self::Cyan => Some("accent-cyan"),
            Self::Emerald => Some("accent-emerald"),
            Self::Fuchsia => Some("accent-fuchsia"),
            Self::Green => Some("accent-green"),
            Self::Indigo => Some("accent-indigo"),
            Self::Lime => Some("accent-lime"),
            Self::Orange => Some("accent-orange"),
            Self::Pink => Some("accent-pink"),
            Self::Purple => Some("accent-purple"),
            Self::Red => Some("accent-red"),
            Self::Rose => Some("accent-rose"),
            Self::Sky => Some("accent-sky"),
            Self::Teal => Some("accent-teal"),
            Self::Violet => Some("accent-violet"),
            Self::Yellow => Some("accent-yellow"),
            Self::Custom(def) => Some(def.css_class),
        }
    }

    #[allow(dead_code)]
    fn from_str_with_custom(s: &str, custom: &[CustomAccentColorDef]) -> Self {
        match s {
            "amber" => Self::Amber,
            "blue" => Self::Blue,
            "cyan" => Self::Cyan,
            "emerald" => Self::Emerald,
            "fuchsia" => Self::Fuchsia,
            "green" => Self::Green,
            "indigo" => Self::Indigo,
            "lime" => Self::Lime,
            "orange" => Self::Orange,
            "pink" => Self::Pink,
            "purple" => Self::Purple,
            "red" => Self::Red,
            "rose" => Self::Rose,
            "sky" => Self::Sky,
            "teal" => Self::Teal,
            "violet" => Self::Violet,
            "yellow" => Self::Yellow,
            other => {
                if let Some(def) = custom.iter().find(|d| d.id == other) {
                    Self::Custom(*def)
                } else {
                    Self::Default
                }
            }
        }
    }
}

// ── ThemeState ──────────────────────────────────────────────────────────

/// Reactive theme state provided via Leptos context.
#[derive(Clone, Copy)]
pub struct ThemeState {
    pub theme: RwSignal<Theme>,
    pub base_color: RwSignal<BaseColor>,
    pub accent_color: RwSignal<AccentColor>,
    pub ui_style: RwSignal<UiStyle>,
    pub zoom_prevention: RwSignal<bool>,
    /// All available base colors (built-in + custom).
    pub all_base_colors: StoredValue<Vec<BaseColor>>,
    /// All available accent colors (built-in + custom).
    pub all_accent_colors: StoredValue<Vec<AccentColor>>,
    /// All available UI styles (built-in + custom).
    pub all_styles: StoredValue<Vec<UiStyle>>,
}

impl ThemeState {
    pub fn set(&self, theme: Theme) {
        self.theme.set(theme);
    }

    pub fn set_base(&self, color: BaseColor) {
        self.base_color.set(color);
    }

    pub fn set_accent(&self, accent: AccentColor) {
        self.accent_color.set(accent);
    }

    pub fn set_style(&self, style: UiStyle) {
        self.ui_style.set(style);
    }

    pub fn set_zoom_prevention(&self, enabled: bool) {
        self.zoom_prevention.set(enabled);
    }

    pub fn toggle_dark_mode(&self) {
        let next = match self.theme.get_untracked() {
            Theme::Dark => Theme::Light,
            _ => Theme::Dark,
        };
        self.theme.set(next);
    }
}

// ── ThemeProvider ────────────────────────────────────────────────────────

/// Provides theme context and manages the `dark` class on `<html>`.
///
/// Place this inside `<App>` (after hydration context is available).
/// It reads the stored preference from `localStorage`, applies the correct
/// class to `<html>`, and keeps it in sync when `theme` changes.
///
/// Pass `custom_base_colors`, `custom_accent_colors`, and `custom_styles`
/// to register project-specific options that appear alongside the built-ins.
#[component]
pub fn ThemeProvider(
    children: Children,
    #[prop(optional)] custom_base_colors: Vec<CustomBaseColorDef>,
    #[prop(optional)] custom_accent_colors: Vec<CustomAccentColorDef>,
    #[prop(optional)] custom_styles: Vec<CustomUiStyleDef>,
) -> impl IntoView {
    let theme = RwSignal::new(Theme::System);
    let base_color = RwSignal::new(BaseColor::Neutral);
    let accent_color = RwSignal::new(AccentColor::Default);
    let ui_style = RwSignal::new(UiStyle::Nova);
    let zoom_prevention = RwSignal::new(true);

    // Build the full lists: built-in + custom
    let all_base: Vec<BaseColor> = BaseColor::BUILTIN
        .iter()
        .copied()
        .chain(custom_base_colors.iter().map(|d| BaseColor::Custom(*d)))
        .collect();
    let all_accent: Vec<AccentColor> = AccentColor::BUILTIN
        .iter()
        .copied()
        .chain(custom_accent_colors.iter().map(|d| AccentColor::Custom(*d)))
        .collect();
    let all_ui_styles: Vec<UiStyle> = UiStyle::BUILTIN
        .iter()
        .copied()
        .chain(custom_styles.iter().map(|d| UiStyle::Custom(*d)))
        .collect();

    let all_base_colors = StoredValue::new(all_base);
    let all_accent_colors = StoredValue::new(all_accent);
    let all_styles = StoredValue::new(all_ui_styles);

    let state = ThemeState {
        theme,
        base_color,
        accent_color,
        ui_style,
        zoom_prevention,
        all_base_colors,
        all_accent_colors,
        all_styles,
    };
    provide_context(state);

    // Keep copies of the custom defs for from_str lookups in effects.
    // Only used in the hydrate feature gate below.
    let _custom_base_defs: &'static [CustomBaseColorDef] = Vec::leak(custom_base_colors);
    let _custom_accent_defs: &'static [CustomAccentColorDef] = Vec::leak(custom_accent_colors);
    let _custom_style_defs: &'static [CustomUiStyleDef] = Vec::leak(custom_styles);

    // Client-side effect: read localStorage, apply class, and react to changes.
    #[cfg(feature = "hydrate")]
    {
        use leptos::prelude::Effect;

        // On mount, read the stored theme.
        Effect::new(move |_| {
            if let Some(window) = web_sys::window()
                && let Ok(Some(storage)) = window.local_storage()
            {
                if let Ok(Some(stored)) = storage.get_item(STORAGE_KEY) {
                    theme.set(Theme::from_str(&stored));
                }
                if let Ok(Some(stored)) = storage.get_item(BASE_STORAGE_KEY) {
                    base_color.set(BaseColor::from_str_with_custom(&stored, _custom_base_defs));
                }
                if let Ok(Some(stored)) = storage.get_item(ACCENT_STORAGE_KEY) {
                    accent_color.set(AccentColor::from_str_with_custom(
                        &stored,
                        _custom_accent_defs,
                    ));
                }
                if let Ok(Some(stored)) = storage.get_item(STYLE_STORAGE_KEY) {
                    ui_style.set(UiStyle::from_str_with_custom(&stored, _custom_style_defs));
                }
                if let Ok(Some(stored)) = storage.get_item(ZOOM_PREVENTION_KEY) {
                    zoom_prevention.set(stored != "false");
                }
            }
        });

        // Whenever theme changes, update <html> class and localStorage.
        Effect::new(move |_| {
            let current = theme.get();

            if let Some(window) = web_sys::window() {
                if let Some(doc) = window.document()
                    && let Some(root) = doc.document_element()
                {
                    let resolved = match current {
                        Theme::System => {
                            if window
                                .match_media("(prefers-color-scheme: dark)")
                                .ok()
                                .flatten()
                                .map(|m| m.matches())
                                .unwrap_or(false)
                            {
                                "dark"
                            } else {
                                "light"
                            }
                        }
                        Theme::Dark => "dark",
                        Theme::Light => "light",
                    };

                    // Inject a <style> into <head> that kills all transitions
                    // while we swap theme classes.
                    let disable_transitions = doc.create_element("style").ok();
                    if let Some(ref el) = disable_transitions {
                        el.set_text_content(Some(
                            "*, *::before, *::after { transition: none !important; }",
                        ));
                        if let Some(head) = doc.head() {
                            let _ = head.append_child(el);
                        }
                    }

                    // Force the browser to process the new stylesheet before
                    // we swap the class.
                    let _ = window.get_computed_style(&root);

                    let opposite = if resolved == "dark" { "light" } else { "dark" };
                    let cl = root.class_list();
                    let _ = cl.add_1(resolved);
                    let _ = cl.remove_1(opposite);

                    // Double-rAF to safely re-enable transitions.
                    if let Some(el) = disable_transitions {
                        let inner = wasm_bindgen::closure::Closure::once(move || {
                            let cb = wasm_bindgen::closure::Closure::once(move || {
                                el.remove();
                            });
                            let _ = web_sys::window()
                                .map(|w| w.request_animation_frame(cb.as_ref().unchecked_ref()));
                            cb.forget();
                        });
                        let _ = window.request_animation_frame(inner.as_ref().unchecked_ref());
                        inner.forget();
                    }
                }

                // Persist to localStorage.
                if let Ok(Some(storage)) = window.local_storage() {
                    let _ = storage.set_item(STORAGE_KEY, current.as_str());
                }
            }
        });

        // Whenever base color changes, swap the theme-* class on <html>.
        Effect::new(move |_| {
            let current = base_color.get();

            if let Some(window) = web_sys::window() {
                if let Some(doc) = window.document()
                    && let Some(root) = doc.document_element()
                {
                    let cl = root.class_list();

                    // Remove all base color theme classes (built-in + custom)
                    all_base_colors.with_value(|colors| {
                        for bc in colors {
                            if let Some(cls) = bc.css_class() {
                                let _ = cl.remove_1(cls);
                            }
                        }
                    });

                    if let Some(cls) = current.css_class() {
                        let _ = cl.add_1(cls);
                    }
                }

                if let Ok(Some(storage)) = window.local_storage() {
                    let _ = storage.set_item(BASE_STORAGE_KEY, current.as_str());
                }
            }
        });

        // Whenever accent color changes, swap the accent-* class on <html>.
        Effect::new(move |_| {
            let current = accent_color.get();

            if let Some(window) = web_sys::window() {
                if let Some(doc) = window.document()
                    && let Some(root) = doc.document_element()
                {
                    let cl = root.class_list();

                    // Remove all accent color classes (built-in + custom)
                    all_accent_colors.with_value(|colors| {
                        for ac in colors {
                            if let Some(cls) = ac.css_class() {
                                let _ = cl.remove_1(cls);
                            }
                        }
                    });

                    if let Some(cls) = current.css_class() {
                        let _ = cl.add_1(cls);
                    }
                }

                if let Ok(Some(storage)) = window.local_storage() {
                    let _ = storage.set_item(ACCENT_STORAGE_KEY, current.as_str());
                }
            }
        });

        // Whenever UI style changes, swap the style-* class on <html>.
        Effect::new(move |_| {
            let current = ui_style.get();

            if let Some(window) = web_sys::window() {
                if let Some(doc) = window.document()
                    && let Some(root) = doc.document_element()
                {
                    let cl = root.class_list();

                    // Remove all style classes (built-in + custom)
                    all_styles.with_value(|styles| {
                        for s in styles {
                            let _ = cl.remove_1(s.css_class());
                        }
                    });

                    let _ = cl.add_1(current.css_class());
                }

                if let Ok(Some(storage)) = window.local_storage() {
                    let _ = storage.set_item(STYLE_STORAGE_KEY, current.as_str());
                }
            }
        });

        // Whenever zoom prevention changes, toggle the flag + persist.
        Effect::new(move |_| {
            let enabled = zoom_prevention.get();

            if let Some(window) = web_sys::window() {
                #[wasm_bindgen::prelude::wasm_bindgen(
                    inline_js = "export function setZoomFlag(v){window.__opsisZoomPrevention=v;}"
                )]
                extern "C" {
                    #[wasm_bindgen::prelude::wasm_bindgen(js_name = "setZoomFlag")]
                    fn set_zoom_flag(v: bool);
                }
                set_zoom_flag(enabled);

                if let Ok(Some(storage)) = window.local_storage() {
                    let _ = storage
                        .set_item(ZOOM_PREVENTION_KEY, if enabled { "true" } else { "false" });
                }
            }
        });
    }

    children()
}
