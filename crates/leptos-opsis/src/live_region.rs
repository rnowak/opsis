//! LiveRegion — a visually hidden `aria-live` region for screen reader announcements.
//!
//! Use this component to announce dynamic changes to assistive technology without
//! requiring visible UI. Content changes are automatically announced by the screen reader.
//!
//! # Example
//!
//! ```rust
//! use leptos_opsis::live_region::{LiveRegion, LiveRegionPoliteness};
//!
//! let announcement = RwSignal::new(String::new());
//!
//! view! {
//!     <LiveRegion message=announcement />
//!     <button on:click=move |_| announcement.set("Item deleted".into())>
//!         "Delete"
//!     </button>
//! }
//! ```

use leptos::prelude::*;

/// Politeness level for the live region.
///
/// - `Polite` (default): Announces at the next convenient opportunity
///   (e.g., after current speech finishes).
/// - `Assertive`: Interrupts the current announcement immediately.
#[derive(Default, Clone, Copy, PartialEq)]
pub enum LiveRegionPoliteness {
    #[default]
    Polite,
    Assertive,
}

impl LiveRegionPoliteness {
    fn as_str(self) -> &'static str {
        match self {
            Self::Polite => "polite",
            Self::Assertive => "assertive",
        }
    }
}

/// Visually-hidden class (screen-reader only). Matches Tailwind's `sr-only`.
const SR_ONLY: &str = "absolute w-px h-px p-0 -m-px overflow-hidden whitespace-nowrap border-0";

// Leptos `style:clip` doesn't support `rect()` easily so we use inline style.
const SR_ONLY_STYLE: &str = "clip:rect(0,0,0,0)";

/// A visually hidden live region that announces content changes to screen readers.
///
/// The region is always present in the DOM (required for `aria-live` to work).
/// When the `message` signal changes, the screen reader announces the new value.
///
/// Use `aria_atomic=true` (default) to announce the entire region content,
/// or `false` to announce only the changed nodes.
#[component]
pub fn LiveRegion(
    /// The message to announce. Set this signal to trigger an announcement.
    #[prop(into)]
    message: Signal<String>,
    /// Politeness level (default: Polite).
    #[prop(optional)]
    politeness: LiveRegionPoliteness,
    /// Whether to announce the entire region (true) or only changes (false).
    /// Default: true.
    #[prop(optional)]
    #[prop(default = true)]
    atomic: bool,
    /// Optional role override. Common values: "status", "alert", "log".
    /// If set to "alert", politeness is implicitly assertive.
    #[prop(optional, into)]
    role: String,
) -> impl IntoView {
    let aria_live = politeness.as_str();
    let aria_atomic = atomic.to_string();
    let role_attr = if role.is_empty() { None } else { Some(role) };

    view! {
        <div
            data-slot="live-region"
            class=SR_ONLY
            style=SR_ONLY_STYLE
            aria-live=aria_live
            aria-atomic=aria_atomic
            role=role_attr
        >
            {move || message.get()}
        </div>
    }
}
