use leptos::prelude::*;

// -- Class strings (from shadcn/ui spinner.tsx) ----------------------------

const SPINNER_BASE: &str = "size-4 animate-spin";

// -- Component ------------------------------------------------------------

/// A spinning loader icon — drop into a `<Button>` for loading states.
///
/// Renders an SVG `<Loader2>` icon from Lucide with `animate-spin`.
/// Add `data-icon="inline-start"` or `data-icon="inline-end"` on the
/// wrapping element when used inside a Button for correct spacing.
#[component]
pub fn Spinner(#[prop(optional, into)] class: String) -> impl IntoView {
    let classes = format!("{} {}", SPINNER_BASE, class);

    // Lucide Loader2 icon — 24×24 viewBox, stroke-based paths
    view! {
        <svg
            class=classes
            role="status"
            aria-label="Loading"
            xmlns="http://www.w3.org/2000/svg"
            width="24"
            height="24"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
        >
            <path d="M21 12a9 9 0 1 1-6.219-8.56" />
        </svg>
    }
}
