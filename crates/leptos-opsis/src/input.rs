use leptos::html;
use leptos::prelude::*;

// -- Class strings --------------------------------------------------------
// CN .cn-input covers: dark:bg-input/30, border-input, focus-visible styles,
//   aria-invalid styles, disabled bg, h-8, rounded-lg, border, bg-transparent,
//   px-2.5, py-1, text-base, transition-colors, file:h-6/text-sm/font-medium,
//   focus-visible:ring-3, aria-invalid:ring-3, md:text-sm.
// Inline covers: w-full, min-w-0, outline, selection colors, file structure,
//   placeholder color, disabled pointer/cursor.

pub const INPUT_BASE: &str = "cn-input";

// -- Component ------------------------------------------------------------

/// A styled text input matching shadcn's Input primitive.
#[component]
pub fn Input(
    /// The input type (e.g. "text", "email", "password", "file").
    #[prop(optional, into)]
    r#type: String,
    /// Additional CSS classes.
    #[prop(optional, into)]
    class: String,
    /// Placeholder text.
    #[prop(optional, into)]
    placeholder: String,
    /// Whether the input is disabled.
    #[prop(optional)]
    disabled: bool,
    /// Whether the input is required.
    #[prop(optional)]
    required: bool,
    /// The input name attribute.
    #[prop(optional, into)]
    name: String,
    /// The input id attribute (for label association).
    #[prop(optional, into)]
    id: String,
    /// Marks the input as invalid (adds `aria-invalid="true"`).
    #[prop(optional)]
    aria_invalid: bool,
    /// Node ref for direct DOM access.
    #[prop(optional)]
    node_ref: NodeRef<html::Input>,
) -> impl IntoView {
    let type_attr = if r#type.is_empty() {
        None
    } else {
        Some(r#type)
    };
    let classes = format!("{INPUT_BASE} {class}");
    let name_attr = if name.is_empty() { None } else { Some(name) };
    let id_attr = if id.is_empty() { None } else { Some(id) };

    view! {
        <input
            type=type_attr
            data-slot="input"
            class=classes
            placeholder=placeholder
            disabled=disabled
            required=required
            name=name_attr
            id=id_attr
            aria-invalid=aria_invalid.then_some("true")
            aria-required=required.then_some("true")
            node_ref=node_ref
        />
    }
}
