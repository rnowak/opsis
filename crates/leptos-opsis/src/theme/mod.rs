mod customizer;

pub use customizer::*;

use leptos::prelude::*;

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
///
/// A custom style can [`extend`](Self::extends) a built-in style: both classes
/// are then applied, so the consumer's CSS only declares its refinements on
/// top of the built-in `.cn-*` rules (import it after opsis to win ties).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CustomUiStyleDef {
    pub id: &'static str,
    pub label: &'static str,
    pub css_class: &'static str,
    /// Class of the built-in style this style builds on, if any.
    pub extends: Option<&'static str>,
}

impl CustomUiStyleDef {
    pub const fn new(id: &'static str, label: &'static str, css_class: &'static str) -> Self {
        Self {
            id,
            label,
            css_class,
            extends: None,
        }
    }

    /// Builds on a built-in style (e.g. `UiStyle::Nova`): its class is applied
    /// alongside [`css_class`](Self::css_class).
    pub const fn extends(mut self, base: UiStyle) -> Self {
        self.extends = Some(base.css_class());
        self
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

    /// Parses a built-in or registered custom base color ID.
    ///
    /// Returns `None` for unknown IDs, so a stored `"neutral"` can be told
    /// apart from an invalid value.
    pub fn parse(s: &str, custom: &[CustomBaseColorDef]) -> Option<Self> {
        Self::BUILTIN
            .iter()
            .copied()
            .find(|c| c.as_str() == s)
            .or_else(|| custom.iter().find(|d| d.id == s).map(|d| Self::Custom(*d)))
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
    Rhea,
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
        Self::Rhea,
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
            Self::Rhea => "rhea",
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
            Self::Rhea => "Rhea",
            Self::Custom(def) => def.label,
        }
    }

    pub const fn css_class(&self) -> &'static str {
        match self {
            Self::Nova => "style-nova",
            Self::Mira => "style-mira",
            Self::Lyra => "style-lyra",
            Self::Maia => "style-maia",
            Self::Luma => "style-luma",
            Self::Sera => "style-sera",
            Self::Vega => "style-vega",
            Self::Rhea => "style-rhea",
            Self::Custom(def) => def.css_class,
        }
    }

    /// Every class applied to `<html>` for this style: its own class plus,
    /// for a custom style, the class of the built-in style it extends.
    pub fn css_classes(&self) -> impl Iterator<Item = &'static str> {
        let extends = match self {
            Self::Custom(def) => def.extends,
            _ => None,
        };
        std::iter::once(self.css_class()).chain(extends)
    }

    /// Parses a built-in or registered custom style ID; `None` when unknown.
    pub fn parse(s: &str, custom: &[CustomUiStyleDef]) -> Option<Self> {
        Self::BUILTIN
            .iter()
            .copied()
            .find(|st| st.as_str() == s)
            .or_else(|| custom.iter().find(|d| d.id == s).map(|d| Self::Custom(*d)))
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

    /// Parses a built-in or registered custom accent ID; `None` when unknown.
    pub fn parse(s: &str, custom: &[CustomAccentColorDef]) -> Option<Self> {
        Self::BUILTIN
            .iter()
            .copied()
            .find(|a| a.as_str() == s)
            .or_else(|| custom.iter().find(|d| d.id == s).map(|d| Self::Custom(*d)))
    }
}

// ── Appearance ──────────────────────────────────────────────────────────

/// A complete style / base color / accent selection.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Appearance {
    pub style: UiStyle,
    pub base_color: BaseColor,
    pub accent_color: AccentColor,
}

impl Appearance {
    pub const fn new(style: UiStyle, base_color: BaseColor, accent_color: AccentColor) -> Self {
        Self {
            style,
            base_color,
            accent_color,
        }
    }
}

impl Default for Appearance {
    /// Nova / Neutral / Default — the opsis defaults.
    fn default() -> Self {
        Self::new(UiStyle::Nova, BaseColor::Neutral, AccentColor::Default)
    }
}

/// Raw appearance values read from `localStorage` (`ui-style`,
/// `ui-base-color`, `ui-accent-color`) before they are validated.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct StoredAppearance {
    pub style: Option<String>,
    pub base_color: Option<String>,
    pub accent_color: Option<String>,
}

/// Input of a [`ThemeProvider`] `restore_appearance` hook.
#[derive(Clone)]
pub struct AppearanceRestore {
    /// The provider's state; use its `find_*` methods to validate IDs.
    pub state: ThemeState,
    /// The raw stored values.
    pub stored: StoredAppearance,
    /// The provider's initial appearance.
    pub initial: Appearance,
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

    /// Current style / base color / accent selection.
    pub fn appearance(&self) -> Appearance {
        Appearance::new(
            self.ui_style.get(),
            self.base_color.get(),
            self.accent_color.get(),
        )
    }

    /// Applies a complete style / base color / accent selection.
    pub fn set_appearance(&self, appearance: Appearance) {
        self.ui_style.set(appearance.style);
        self.base_color.set(appearance.base_color);
        self.accent_color.set(appearance.accent_color);
    }

    /// Looks up a registered (built-in or custom) style by ID.
    pub fn find_style(&self, id: &str) -> Option<UiStyle> {
        self.all_styles
            .with_value(|all| all.iter().copied().find(|s| s.as_str() == id))
    }

    /// Looks up a registered (built-in or custom) base color by ID.
    pub fn find_base_color(&self, id: &str) -> Option<BaseColor> {
        self.all_base_colors
            .with_value(|all| all.iter().copied().find(|c| c.as_str() == id))
    }

    /// Looks up a registered (built-in or custom) accent color by ID.
    pub fn find_accent_color(&self, id: &str) -> Option<AccentColor> {
        self.all_accent_colors
            .with_value(|all| all.iter().copied().find(|a| a.as_str() == id))
    }

    /// Default restoration: each valid stored ID, else the initial value.
    pub fn resolve_stored(&self, stored: &StoredAppearance, initial: Appearance) -> Appearance {
        Appearance::new(
            stored
                .style
                .as_deref()
                .and_then(|id| self.find_style(id))
                .unwrap_or(initial.style),
            stored
                .base_color
                .as_deref()
                .and_then(|id| self.find_base_color(id))
                .unwrap_or(initial.base_color),
            stored
                .accent_color
                .as_deref()
                .and_then(|id| self.find_accent_color(id))
                .unwrap_or(initial.accent_color),
        )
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
///
/// `initial_appearance` is used for SSR, the first hydrated render and any
/// stored value that is missing or unknown (default: Nova / Neutral / Default).
/// Keep it equal to [`crate::shell::ThemeScript`]'s defaults.
///
/// `restore_appearance` replaces the default restoration of the stored
/// style / base / accent IDs. It runs once in the browser, inside the initial
/// restore effect and before any value is persisted, so it can apply a
/// consumer policy (presets, migrations) without racing opsis' own writes.
#[component]
pub fn ThemeProvider(
    children: Children,
    #[prop(optional)] custom_base_colors: Vec<CustomBaseColorDef>,
    #[prop(optional)] custom_accent_colors: Vec<CustomAccentColorDef>,
    #[prop(optional)] custom_styles: Vec<CustomUiStyleDef>,
    #[prop(optional)] initial_appearance: Option<Appearance>,
    #[prop(optional, into)] restore_appearance: Option<Callback<AppearanceRestore, Appearance>>,
) -> impl IntoView {
    let initial = initial_appearance.unwrap_or_default();
    let theme = RwSignal::new(Theme::System);
    let base_color = RwSignal::new(initial.base_color);
    let accent_color = RwSignal::new(initial.accent_color);
    let ui_style = RwSignal::new(initial.style);
    let zoom_prevention = RwSignal::new(false);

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

    #[cfg(not(feature = "hydrate"))]
    let _ = (initial, restore_appearance);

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
                if let Ok(Some(stored)) = storage.get_item(ZOOM_PREVENTION_KEY) {
                    zoom_prevention.set(stored == "true");
                }
            }
            // Untracked: the hook may read signals, but restoration runs once.
            let restored = untrack(|| {
                let stored = read_stored_appearance();
                match restore_appearance {
                    Some(hook) => hook.run(AppearanceRestore {
                        state,
                        stored,
                        initial,
                    }),
                    None => state.resolve_stored(&stored, initial),
                }
            });
            state.set_appearance(restored);
        });

        // Bumped when the OS colour scheme changes so System mode re-resolves.
        let os_tick = RwSignal::new(0u32);
        if let Some(mql) = web_sys::window()
            .and_then(|w| w.match_media("(prefers-color-scheme: dark)").ok().flatten())
        {
            crate::hooks::use_event_listener(mql.into(), "change", false, move |_| {
                if theme.try_get_untracked() == Some(Theme::System) {
                    let _ = os_tick.try_update(|n| *n = n.wrapping_add(1));
                }
            });
        }

        // Whenever theme changes, update <html> class and localStorage.
        Effect::new(move |_| {
            let current = theme.get();
            os_tick.track();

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
                        request_animation_frame(move || {
                            request_animation_frame(move || el.remove());
                        });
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
                        for cls in styles.iter().flat_map(UiStyle::css_classes) {
                            let _ = cl.remove_1(cls);
                        }
                    });

                    for cls in current.css_classes() {
                        let _ = cl.add_1(cls);
                    }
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

/// Reads the raw stored style / base / accent IDs (all `None` when storage is
/// unavailable).
#[cfg(feature = "hydrate")]
fn read_stored_appearance() -> StoredAppearance {
    let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) else {
        return StoredAppearance::default();
    };
    let get = |key: &str| storage.get_item(key).ok().flatten();
    StoredAppearance {
        style: get(STYLE_STORAGE_KEY),
        base_color: get(BASE_STORAGE_KEY),
        accent_color: get(ACCENT_STORAGE_KEY),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TELIA: CustomBaseColorDef = CustomBaseColorDef::new("telia", "Telia", "theme-telia");
    const BRAND: CustomUiStyleDef = CustomUiStyleDef::new("brand", "Brand", "brand-ui");

    #[test]
    fn parse_distinguishes_unknown_from_defaults() {
        assert_eq!(BaseColor::parse("neutral", &[]), Some(BaseColor::Neutral));
        assert_eq!(BaseColor::parse("bogus", &[]), None);
        assert_eq!(
            AccentColor::parse("default", &[]),
            Some(AccentColor::Default)
        );
        assert_eq!(AccentColor::parse("bogus", &[]), None);
        assert_eq!(UiStyle::parse("nova", &[]), Some(UiStyle::Nova));
        assert_eq!(UiStyle::parse("bogus", &[]), None);
    }

    #[test]
    fn parse_finds_custom_definitions() {
        assert_eq!(
            BaseColor::parse("telia", &[TELIA]),
            Some(BaseColor::Custom(TELIA))
        );
        assert_eq!(
            UiStyle::parse("brand", &[BRAND]),
            Some(UiStyle::Custom(BRAND))
        );
        assert_eq!(UiStyle::Custom(BRAND).css_class(), "brand-ui");
    }

    #[test]
    fn extending_style_applies_both_classes() {
        let plain: Vec<_> = UiStyle::Custom(BRAND).css_classes().collect();
        assert_eq!(plain, ["brand-ui"]);
        let ext = BRAND.extends(UiStyle::Nova);
        let classes: Vec<_> = UiStyle::Custom(ext).css_classes().collect();
        assert_eq!(classes, ["brand-ui", "style-nova"]);
        assert_eq!(
            UiStyle::Mira.css_classes().collect::<Vec<_>>(),
            ["style-mira"]
        );
    }

    #[test]
    fn resolve_stored_uses_initial_for_missing_or_unknown_values() {
        let owner = Owner::new();
        owner.with(|| {
            let state = ThemeState {
                theme: RwSignal::new(Theme::System),
                base_color: RwSignal::new(BaseColor::Neutral),
                accent_color: RwSignal::new(AccentColor::Default),
                ui_style: RwSignal::new(UiStyle::Nova),
                zoom_prevention: RwSignal::new(true),
                all_base_colors: StoredValue::new(vec![
                    BaseColor::Neutral,
                    BaseColor::Custom(TELIA),
                ]),
                all_accent_colors: StoredValue::new(vec![AccentColor::Default, AccentColor::Blue]),
                all_styles: StoredValue::new(vec![UiStyle::Nova, UiStyle::Custom(BRAND)]),
            };
            let initial = Appearance::new(
                UiStyle::Custom(BRAND),
                BaseColor::Custom(TELIA),
                AccentColor::Blue,
            );
            let stored = StoredAppearance {
                style: Some("nova".into()),
                base_color: Some("bogus".into()),
                accent_color: None,
            };
            assert_eq!(
                state.resolve_stored(&stored, initial),
                Appearance::new(UiStyle::Nova, BaseColor::Custom(TELIA), AccentColor::Blue)
            );
        });
    }
}
