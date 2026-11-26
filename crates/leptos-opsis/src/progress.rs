use leptos::prelude::*;

// -- Class strings --------------------------------------------------------
// CN classes own: appearance (bg-muted, bg-primary), theming-coupled sizing
//   (h-1, rounded-full), font styling.
// Inline Tailwind owns: layout, overflow, transitions, structure.

const PROGRESS_BASE: &str = "cn-progress cn-progress-root";

const PROGRESS_INDICATOR_BASE: &str = "cn-progress-indicator h-full w-full flex-1 transition-all";

// -- Component ------------------------------------------------------------

/// Displays a progress bar indicating task completion.
///
/// `value` is a percentage (0–100). The indicator width is set via
/// `translateX` transform, matching the Radix UI primitive approach.
#[component]
pub fn Progress(
    #[prop(into)] value: Signal<f64>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let root_classes = format!("{} {}", PROGRESS_BASE, class);

    let indicator_style = move || {
        let v = value.get().clamp(0.0, 100.0);
        format!("transform: translateX(-{}%)", 100.0 - v)
    };

    view! {
        <div
            data-slot="progress"
            role="progressbar"
            aria-valuemin=0
            aria-valuemax=100
            aria-valuenow=move || value.get() as i64
            class=root_classes
        >
            <div
                data-slot="progress-indicator"
                class=PROGRESS_INDICATOR_BASE
                style=indicator_style
            />
        </div>
    }
}
