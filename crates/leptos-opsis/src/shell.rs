//! SSR shell script components.
//!
//! These are `<script>` and `<style>` tags that should be placed in the HTML
//! shell to run **before** first paint or hydration. They are not hydrated
//! components — they render as raw HTML in the SSR output.
//!
//! # Usage
//!
//! ```rust,ignore
//! use leptos_opsis::shell::*;
//! use leptos_opsis::theme::UiStyle;
//!
//! pub fn shell(options: LeptosOptions) -> impl IntoView {
//!     view! {
//!         <!DOCTYPE html>
//!         <html lang="en">
//!             <head>
//!                 // ... <meta>, <AutoReload>, <HydrationScripts>, <MetaTags> ...
//!                 <ThemeScript default_style=UiStyle::Nova />
//!                 <LoadingBar />
//!                 <ZoomPreventionScript />
//!             </head>
//!             <body>
//!                 <App/>
//!                 <CollapsibleRestoreScript />
//!             </body>
//!         </html>
//!     }
//! }
//! ```

use crate::theme::UiStyle;
use leptos::prelude::*;

/// Applies theme classes from `localStorage` before first paint to prevent FOUC.
///
/// Reads the following keys (matching [`crate::theme::ThemeProvider`] storage):
/// - `ui-style` → adds `style-{name}` class on `<html>`
/// - `ui-theme` → adds `dark` class if dark or system-prefers-dark
/// - `ui-base-color` → adds `theme-{color}` class (skips "neutral")
/// - `ui-accent-color` → adds `accent-{color}` class (skips "default")
///
/// Place in `<head>` before any `<link>` or `<Stylesheet>` tags.
#[component]
pub fn ThemeScript(
    /// The default UI style when nothing is stored in localStorage.
    #[prop(default = UiStyle::Nova)]
    default_style: UiStyle,
) -> impl IntoView {
    let default = default_style.as_str();
    // Safety: UiStyle::as_str() returns one of a fixed set of ASCII identifiers
    // (e.g. "nova", "mira") — no escaping needed in the JS template.
    let js = format!(
        r#"(function () {{
    try {{
        var d = document.documentElement;

        // UI style (nova, mira, etc.)
        var s = localStorage.getItem('ui-style') || '{}';
        d.classList.add('style-' + s);

        // Dark / light mode
        var t = localStorage.getItem('ui-theme');
        if (t === 'dark' || (t !== 'light' && matchMedia('(prefers-color-scheme:dark)').matches)) {{
            d.classList.add('dark');
        }}

        // Base color palette
        var c = localStorage.getItem('ui-base-color');
        if (c && c !== 'neutral') d.classList.add('theme-' + c);

        // Accent color
        var a = localStorage.getItem('ui-accent-color');
        if (a && a !== 'default') d.classList.add('accent-' + a);
    }} catch (e) {{}}
}})()"#,
        default
    );
    view! { <script>{js}</script> }
}

/// Animated loading bar shown at the top of the page during initial load.
///
/// Creates a `#loading-bar` div on `<html>` (not `<body>`, to avoid hydration
/// interference) with a CSS sliding animation. The bar stays visible until the
/// consumer dismisses it by adding the `done` class.
///
/// # Dismissing
///
/// After hydration completes, add the `done` class and optionally remove the element:
///
/// ```rust,ignore
/// if let Some(bar) = document().get_element_by_id("loading-bar") {
///     let _ = bar.class_list().add_1("done");
///     // Optionally remove after fade-out transition (300ms)
/// }
/// ```
///
/// Place in `<head>`.
#[component]
pub fn LoadingBar(
    /// Bar color as a CSS value. Can be a concrete color like `"oklch(0.623 0.214 259.815)"`
    /// or a CSS variable with fallback like `"var(--primary, oklch(0.623 0.214 259.815))"`.
    ///
    /// Defaults to a blue shade that works well on both light and dark backgrounds.
    #[prop(default = "oklch(0.623 0.214 259.815)")]
    color: &'static str,
) -> impl IntoView {
    // CSS is safe to interpolate: `color` is &'static str from compile-time props.
    let css = format!(
        r#"@keyframes loading-bar-slide {{
    0%   {{ transform: translateX(-100%); }}
    100% {{ transform: translateX(300%); }}
}}
#loading-bar {{
    position: fixed;
    top: 0;
    left: 0;
    width: 100%;
    height: 2px;
    z-index: 9999;
    overflow: hidden;
    background: transparent;
}}
#loading-bar::after {{
    content: '';
    display: block;
    width: 33%;
    height: 100%;
    background: {};
    animation: loading-bar-slide 1s ease-in-out infinite;
}}
#loading-bar.done {{
    opacity: 0;
    transition: opacity 0.3s ease;
}}"#,
        color
    );

    // Idempotent: guards against double-insertion.
    let js = r#"(function () {
    if (!document.getElementById('loading-bar')) {
        var b = document.createElement('div');
        b.id = 'loading-bar';
        document.documentElement.appendChild(b);
    }
})()"#;

    view! {
        <style>{css}</style>
        <script>{js}</script>
    }
}

/// Prevents browser zoom via keyboard shortcuts and gestures.
///
/// Blocks Ctrl/Cmd + scroll, Ctrl/Cmd + /-/0, and pinch gestures. Reads
/// `localStorage` key `ui-zoom-prevention` (default: enabled). The runtime
/// flag `window.__opsisZoomPrevention` can be toggled programmatically.
///
/// Place in `<head>`.
#[component]
pub fn ZoomPreventionScript() -> impl IntoView {
    let js = r#"(function () {
    var enabled = localStorage.getItem('ui-zoom-prevention') !== 'false';
    window.__opsisZoomPrevention = enabled;

    document.addEventListener('keydown', function (e) {
        if (!window.__opsisZoomPrevention) return;
        if ((e.ctrlKey || e.metaKey) && (e.key === '+' || e.key === '-' || e.key === '=' || e.key === '0')) {
            e.preventDefault();
        }
    });

    document.addEventListener('wheel', function (e) {
        if (window.__opsisZoomPrevention && e.ctrlKey) e.preventDefault();
    }, { passive: false });

    document.addEventListener('gesturestart', function (e) {
        if (window.__opsisZoomPrevention) e.preventDefault();
    });

    document.addEventListener('gesturechange', function (e) {
        if (window.__opsisZoomPrevention) e.preventDefault();
    });
})()"#;

    view! { <script>{js}</script> }
}

/// Dismisses the loading bar created by [`LoadingBar`].
///
/// Adds the `done` class (triggering a CSS fade-out), then removes the element
/// from the DOM after the transition completes (350 ms).
///
/// Call this once after hydration is complete — typically right after
/// `leptos::mount::hydrate_body(App)`.
///
/// This is a no-op if the `#loading-bar` element doesn't exist.
#[cfg(feature = "hydrate")]
pub fn dismiss_loading_bar() {
    use wasm_bindgen::JsCast;

    let Some(bar) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.get_element_by_id("loading-bar"))
    else {
        return;
    };

    let _ = bar.class_list().add_1("done");

    // Remove from DOM after the fade-out transition.
    let cb = wasm_bindgen::closure::Closure::once_into_js(move || {
        bar.remove();
    });
    let _ = web_sys::window()
        .unwrap()
        .set_timeout_with_callback_and_timeout_and_arguments_0(cb.as_ref().unchecked_ref(), 350);
}

/// Restores persisted collapsible open/close state from `localStorage`.
///
/// Queries all `[data-persist-key]` elements (rendered by [`crate::collapsible::Collapsible`]
/// with the `storage_key` prop) and patches their `data-state` attribute and
/// content grid class before the browser paints — so users never see the wrong state.
///
/// **Must be placed in `<body>` after the app component** so the SSR-rendered DOM
/// is already in the document when the script runs.
#[component]
pub fn CollapsibleRestoreScript() -> impl IntoView {
    let js = r#"(function () {
    try {
        var els = document.querySelectorAll('[data-persist-key]');
        els.forEach(function (el) {
            var key = el.getAttribute('data-persist-key');
            if (!key) return;
            var val = localStorage.getItem(key);

            if (val === 'true') {
                el.setAttribute('data-state', 'open');
                var c = el.querySelector('[data-slot=collapsible-content]');
                if (c) {
                    c.setAttribute('data-state', 'open');
                    c.className = c.className.replace('grid-rows-[0fr]', 'grid-rows-[1fr]');
                }
            } else if (val === 'false') {
                el.setAttribute('data-state', 'closed');
                var c = el.querySelector('[data-slot=collapsible-content]');
                if (c) {
                    c.setAttribute('data-state', 'closed');
                    c.className = c.className.replace('grid-rows-[1fr]', 'grid-rows-[0fr]');
                }
            }
        });
    } catch (e) {}
})()"#;

    view! { <script>{js}</script> }
}
