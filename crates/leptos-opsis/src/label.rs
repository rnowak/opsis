use leptos::prelude::*;

// -- Class strings --------------------------------------------------------
// CN .cn-label covers: gap-2, text-sm, leading-none, font-medium,
//   disabled opacity (group + peer).
// Inline covers: layout, select-none, disabled pointer-events/cursor.

const LABEL_BASE: &str = "cn-label";

// -- Component ------------------------------------------------------------

/// A styled `<label>` element matching shadcn's Label primitive.
///
/// Pass `for_id` to associate with an input element via the `for` attribute.
#[component]
pub fn Label(
    #[prop(optional, into)] for_id: String,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let classes = format!("{} {}", LABEL_BASE, class);

    let for_attr = if for_id.is_empty() {
        None
    } else {
        Some(for_id)
    };

    view! {
        <label data-slot="label" for=for_attr class=classes>
            {children()}
        </label>
    }
}
