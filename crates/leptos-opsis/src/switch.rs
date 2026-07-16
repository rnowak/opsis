use leptos::prelude::*;

// -- Class strings --------------------------------------------------------
// CN class (`cn-switch`) owns: checked/unchecked bg, focus-visible ring,
// aria-invalid ring, border, rounded, shrink-0, sizing per data-size.
// Inline Tailwind owns: peer, group, layout, shadow, transition, outline,
// disabled states.

const SWITCH_BASE: &str = "cn-switch peer group/switch";

// CN class (`cn-switch-thumb`) owns: bg, rounded, sizing per group data-size,
// translate per checked/unchecked state.
// Inline Tailwind owns: pointer-events, display, ring, transition.

const THUMB_BASE: &str = "cn-switch-thumb pointer-events-none block ring-0 transition-transform";

// -- Size enum ------------------------------------------------------------

#[derive(Default, Clone, Copy, PartialEq)]
pub enum SwitchSize {
    #[default]
    Default,
    Sm,
}

impl SwitchSize {
    fn data_value(&self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
        }
    }
}

// -- Component ------------------------------------------------------------

/// A toggle switch matching shadcn/ui's Switch.
///
/// Controlled usage: pass `checked` (an `RwSignal<bool>`) — the component
/// reads and writes it on toggle.
///
/// Uncontrolled usage: pass `default_checked` for the initial value.
///
/// For form submission, pass `name` — a hidden `<input>` is rendered alongside
/// the visual switch.
#[component]
pub fn Switch(
    /// Controlled checked state.
    #[prop(optional, into)]
    checked: Option<RwSignal<bool>>,
    /// Initial value for uncontrolled mode.
    #[prop(optional)]
    default_checked: bool,
    /// Size of the switch.
    #[prop(optional)]
    size: SwitchSize,
    /// Disables the switch.
    #[prop(optional, into)]
    disabled: MaybeProp<bool>,
    /// Hidden input `name` for form submission.
    #[prop(optional, into)]
    name: String,
    /// Hidden input `value` submitted when checked. Defaults to `"on"`.
    #[prop(default = "on".into(), into)]
    value: String,
    /// Callback fired when the checked state changes.
    #[prop(optional, into)]
    on_checked_change: Option<Callback<bool>>,
    /// Extra CSS classes on the root element.
    #[prop(optional, into)]
    class: String,
) -> impl IntoView {
    let is_checked = checked.unwrap_or_else(|| RwSignal::new(default_checked));

    let toggle = move || {
        if disabled.get().unwrap_or(false) {
            return;
        }
        is_checked.update(|v| *v = !*v);
        if let Some(cb) = &on_checked_change {
            cb.run(is_checked.get_untracked());
        }
    };

    let classes = format!("{SWITCH_BASE} {class}");
    let has_name = !name.is_empty();

    view! {
        <button
            type="button"
            role="switch"
            data-slot="switch"
            data-size=size.data_value()
            aria-checked=move || if is_checked.get() { "true" } else { "false" }
            data-state=move || if is_checked.get() { "checked" } else { "unchecked" }
            data-checked=move || is_checked.get().then_some("")
            disabled=move || disabled.get().unwrap_or(false)
            class=classes
            on:click=move |_| toggle()
            on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                if ev.key() == " " || ev.key() == "Enter" {
                    ev.prevent_default();
                    toggle();
                }
            }
        >
            <span
                data-slot="switch-thumb"
                data-state=move || if is_checked.get() { "checked" } else { "unchecked" }
                class=THUMB_BASE
            />
        </button>
        {move || {
            if has_name {
                Some(view! {
                    <input
                        type="hidden"
                        name=name.clone()
                        value=if is_checked.get() { value.clone() } else { String::new() }
                    />
                })
            } else {
                None
            }
        }}
    }
}
