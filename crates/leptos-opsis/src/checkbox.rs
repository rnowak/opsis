use leptos::prelude::*;

use super::icons::{CheckIcon, MinusIcon};

// -- Class strings --------------------------------------------------------
// CN class (`cn-checkbox`) owns: size, border, rounded, colors, checked states,
// focus-visible ring, aria-invalid, disabled opacity (via field group), transition.
// Inline Tailwind owns: shrink, shadow, outline, peer, cursor states.

const CHECKBOX_BASE: &str = "cn-checkbox peer";

const INDICATOR_BASE: &str =
    "cn-checkbox-indicator grid place-content-center text-current pointer-events-none";

// -- Component ------------------------------------------------------------

/// A checkbox control matching shadcn/ui's Checkbox.
///
/// Controlled usage: pass `checked` (an `RwSignal<bool>`) — the component
/// reads and writes it on toggle.
///
/// Uncontrolled usage: pass `default_checked` for the initial value.
///
/// For form submission, pass `name` — a hidden `<input type="checkbox">` is
/// rendered alongside the visual checkbox.
#[component]
pub fn Checkbox(
    /// Controlled checked state.
    #[prop(optional, into)]
    checked: Option<RwSignal<bool>>,
    /// Initial value for uncontrolled mode.
    #[prop(optional)]
    default_checked: bool,
    /// Indeterminate (partial) state — shows a minus icon instead of a check.
    /// The checkbox visually appears checked (filled) but with a dash.
    #[prop(optional, into)]
    indeterminate: MaybeProp<bool>,
    /// Disables the checkbox.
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
    /// Extra CSS classes.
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

    let classes = format!("{CHECKBOX_BASE} {class}");
    let has_name = !name.is_empty();

    view! {
        <button
            type="button"
            role="checkbox"
            data-slot="checkbox"
            aria-checked=move || {
                if indeterminate.get().unwrap_or(false) { "mixed" }
                else if is_checked.get() { "true" }
                else { "false" }
            }
            data-state=move || {
                if indeterminate.get().unwrap_or(false) { "indeterminate" }
                else if is_checked.get() { "checked" }
                else { "unchecked" }
            }
            data-checked=move || is_checked.get().then_some("")
            disabled=move || disabled.get().unwrap_or(false)
            class=classes
            on:click=move |ev: leptos::ev::MouseEvent| {
                // Stop propagation so a wrapping <label> doesn't fire a
                // second synthetic click on this button (double-toggle).
                ev.stop_propagation();
                toggle();
            }
            // Native <button> already converts Space/Enter into click events,
            // so no on:keydown handler is needed — it would double-toggle.
        >
            <Show when=move || is_checked.get() || indeterminate.get().unwrap_or(false)>
                <span data-slot="checkbox-indicator" class=INDICATOR_BASE>
                    {move || if indeterminate.get().unwrap_or(false) {
                        view! { <MinusIcon class="size-3.5".to_string() /> }.into_any()
                    } else {
                        view! { <CheckIcon class="size-3.5".to_string() /> }.into_any()
                    }}
                </span>
            </Show>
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
