use leptos::prelude::*;

// -- Class strings --------------------------------------------------------
// CN class (`cn-toggle`) owns: hover text, pressed/on bg, focus-visible ring,
// aria-invalid, gap, rounded, text-sm, font-medium, transition, svg sizing.
// Inline Tailwind owns: layout, whitespace, outline reset, disabled behavior, svg behavior.

const TOGGLE_BASE: &str = "cn-toggle group/toggle";

// -- Variant enum ---------------------------------------------------------

#[derive(Default, Clone, Copy, PartialEq)]
pub enum ToggleVariant {
    #[default]
    Default,
    Outline,
}

impl ToggleVariant {
    pub fn classes(&self) -> &'static str {
        match self {
            Self::Default => "cn-toggle-variant-default",
            Self::Outline => "cn-toggle-variant-outline",
        }
    }
}

// -- Size enum ------------------------------------------------------------

#[derive(Default, Clone, Copy, PartialEq)]
pub enum ToggleSize {
    #[default]
    Default,
    Sm,
    Lg,
}

impl ToggleSize {
    pub fn classes(&self) -> &'static str {
        match self {
            Self::Default => "cn-toggle-size-default",
            Self::Sm => "cn-toggle-size-sm",
            Self::Lg => "cn-toggle-size-lg",
        }
    }
}

// -- Component ------------------------------------------------------------

/// A two-state toggle button matching shadcn/ui's Toggle.
///
/// Controlled usage: pass `pressed` (an `RwSignal<bool>`) — the component
/// reads and writes it on toggle.
///
/// Uncontrolled usage: pass `default_pressed` for the initial value.
#[component]
pub fn Toggle(
    /// Style variant.
    #[prop(optional)]
    variant: ToggleVariant,
    /// Size variant.
    #[prop(optional)]
    size: ToggleSize,
    /// Controlled pressed state.
    #[prop(optional, into)]
    pressed: Option<RwSignal<bool>>,
    /// Initial value for uncontrolled mode.
    #[prop(optional)]
    default_pressed: bool,
    /// Disables the toggle.
    #[prop(optional, into)]
    disabled: MaybeProp<bool>,
    /// Callback fired when the pressed state changes.
    #[prop(optional, into)]
    on_pressed_change: Option<Callback<bool>>,
    /// Extra CSS classes.
    #[prop(optional, into)]
    class: String,
    children: Children,
) -> impl IntoView {
    let is_pressed = pressed.unwrap_or_else(|| RwSignal::new(default_pressed));

    let toggle = move || {
        if disabled.get().unwrap_or(false) {
            return;
        }
        is_pressed.update(|v| *v = !*v);
        if let Some(cb) = &on_pressed_change {
            cb.run(is_pressed.get_untracked());
        }
    };

    let classes = format!(
        "{} {} {} {}",
        TOGGLE_BASE,
        variant.classes(),
        size.classes(),
        class,
    );

    view! {
        <button
            type="button"
            data-slot="toggle"
            aria-pressed=move || if is_pressed.get() { "true" } else { "false" }
            data-state=move || if is_pressed.get() { "on" } else { "off" }
            disabled=move || disabled.get().unwrap_or(false)
            class=classes
            on:click=move |_| toggle()
        >
            {children()}
        </button>
    }
}
