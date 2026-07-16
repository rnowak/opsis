#![allow(non_snake_case)]

pub mod avatar;
pub mod badge;
pub mod breadcrumb;
pub mod button;
pub mod button_group;
pub mod card;
pub mod checkbox;
pub mod collapsible;
pub mod command;
pub mod dialog;
pub mod dropdown_menu;
pub mod field;
pub mod hooks;
pub mod icons;
pub mod input;
pub mod input_group;
pub mod item;
pub mod label;
pub mod live_region;
pub mod popover;
pub mod progress;
pub mod radio_group;
pub mod scroll_area;
pub mod select;
pub mod separator;
pub mod sheet;
pub mod shell;
pub mod sidebar;
pub mod spinner;
pub mod switch;
pub mod table;
pub mod tabs;
pub mod theme;
pub mod toast;
pub mod toggle;
pub mod tooltip;

// Re-exports for backward compatibility (moved to hooks/)
pub use hooks::navigation_guard;
pub use hooks::use_persisted;

/// Re-export the `svg_icon!` proc macro for compile-time SVG icon generation.
///
/// Requires the `svg-icons` feature flag.
#[cfg(feature = "svg-icons")]
pub use leptos_opsis_macros::svg_icon;

/// Pre-compiled opsis CSS, embedded in the binary.
///
/// Requires the `embedded-css` feature and `npm run build` in the opsis repo.
#[cfg(feature = "embedded-css")]
pub mod embedded {
    /// Minified opsis CSS containing all CN classes, resolved utilities, and custom utilities.
    pub const CSS: &str = include_str!("../dist/opsis.min.css");

    /// Injects opsis component styles into the document `<head>`.
    ///
    /// Add this once in your app shell — no external CSS import needed.
    /// ```rust,ignore
    /// use leptos_opsis::embedded::OpsisStyles;
    /// view! { <OpsisStyles /> }
    /// ```
    #[leptos::component]
    pub fn OpsisStyles() -> impl leptos::IntoView {
        use leptos::prelude::*;
        leptos::view! { <leptos_meta::Style id="opsis">{CSS}</leptos_meta::Style> }
    }
}
