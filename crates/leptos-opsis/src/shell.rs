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

use crate::theme::{
    AccentColor, Appearance, BaseColor, CustomAccentColorDef, CustomBaseColorDef, CustomUiStyleDef,
    UiStyle,
};
use leptos::prelude::*;

/// Applies theme classes from `localStorage` before first paint to prevent FOUC.
///
/// Reads the following keys (matching [`crate::theme::ThemeProvider`] storage):
/// - `ui-style` → adds the style's classes on `<html>`
/// - `ui-theme` → adds `dark` class if dark or system-prefers-dark
/// - `ui-base-color` → adds the base color's class (none for "neutral")
/// - `ui-accent-color` → adds the accent's class (none for "default")
///
/// Pass the same `initial_appearance` and `custom_*` definitions as to
/// [`crate::theme::ThemeProvider`], so the script maps IDs to the registered
/// classes and falls back to the same defaults. Without any custom
/// definitions or `resolver`, unregistered IDs keep the historical
/// `style-{id}` / `theme-{id}` / `accent-{id}` convention.
///
/// `resolver` is an optional, trusted JavaScript function expression
/// `function (stored, registry) { return { style, base, accent }; }` that
/// mirrors a `restore_appearance` hook. `stored` holds the raw stored IDs
/// (`style`, `base`, `accent`, possibly `null`); `registry` holds the
/// registered IDs (`styles`, `bases`, `accents` maps) and `initial` IDs.
/// Returned IDs are validated against the registry; if it throws or returns
/// nothing, the stored IDs are used.
///
/// Place in `<head>` before any `<link>` or `<Stylesheet>` tags.
#[component]
pub fn ThemeScript(
    /// The default UI style when nothing is stored in localStorage.
    /// Ignored when `initial_appearance` is set.
    #[prop(default = UiStyle::Nova)]
    default_style: UiStyle,
    /// Defaults for missing or unknown stored values (see `ThemeProvider`).
    #[prop(optional)]
    initial_appearance: Option<Appearance>,
    #[prop(optional)] custom_styles: Vec<CustomUiStyleDef>,
    #[prop(optional)] custom_base_colors: Vec<CustomBaseColorDef>,
    #[prop(optional)] custom_accent_colors: Vec<CustomAccentColorDef>,
    /// Trusted JavaScript function expression; see above.
    #[prop(optional)]
    resolver: Option<&'static str>,
) -> impl IntoView {
    let initial = initial_appearance.unwrap_or_else(|| {
        Appearance::new(default_style, BaseColor::Neutral, AccentColor::Default)
    });
    let js = theme_script_js(
        initial,
        &custom_styles,
        &custom_base_colors,
        &custom_accent_colors,
        resolver,
    );
    view! { <script>{js}</script> }
}

/// Builds the [`ThemeScript`] source. Public so consumers can test their
/// resolver against the exact script that runs before first paint.
pub fn theme_script_js(
    initial: Appearance,
    custom_styles: &[CustomUiStyleDef],
    custom_base_colors: &[CustomBaseColorDef],
    custom_accent_colors: &[CustomAccentColorDef],
    resolver: Option<&str>,
) -> String {
    let styles = UiStyle::BUILTIN
        .iter()
        .copied()
        .chain(custom_styles.iter().map(|d| UiStyle::Custom(*d)))
        .map(|s| (s.as_str(), s.css_classes().collect::<Vec<_>>()));
    let bases = BaseColor::BUILTIN
        .iter()
        .copied()
        .chain(custom_base_colors.iter().map(|d| BaseColor::Custom(*d)))
        .map(|b| (b.as_str(), b.css_class().into_iter().collect::<Vec<_>>()));
    let accents = AccentColor::BUILTIN
        .iter()
        .copied()
        .chain(custom_accent_colors.iter().map(|d| AccentColor::Custom(*d)))
        .map(|a| (a.as_str(), a.css_class().into_iter().collect::<Vec<_>>()));
    let registry = format!(
        "{{\"styles\":{},\"bases\":{},\"accents\":{},\"initial\":{{\"style\":{},\"base\":{},\"accent\":{}}}}}",
        js_class_map(styles),
        js_class_map(bases),
        js_class_map(accents),
        js_str(initial.style.as_str()),
        js_str(initial.base_color.as_str()),
        js_str(initial.accent_color.as_str()),
    );
    let strict = resolver.is_some()
        || !custom_styles.is_empty()
        || !custom_base_colors.is_empty()
        || !custom_accent_colors.is_empty();
    let resolver = match resolver {
        Some(src) => {
            let lower = src.to_ascii_lowercase();
            assert!(
                !lower.contains("</script") && !lower.contains("<!--"),
                "ThemeScript resolver must not contain `</script` or `<!--`"
            );
            format!("({src})")
        }
        None => "null".to_owned(),
    };
    format!(
        r#"(function () {{
    var R = {registry};
    var resolve = {resolver};
    var strict = {strict};
    var d = document.documentElement;
    function get(k) {{ try {{ return localStorage.getItem(k); }} catch (e) {{ return null; }} }}
    function has(m, id) {{ return typeof id === 'string' && Object.prototype.hasOwnProperty.call(m, id); }}
    function pick(m, id, prefix, def) {{
        if (has(m, id)) return m[id];
        // Unregistered IDs keep the historical `<prefix><id>` convention.
        if (!strict && typeof id === 'string' && /^[a-z0-9][a-z0-9-]*$/.test(id)) return [prefix + id];
        return m[def] || [];
    }}
    function add(cls) {{ for (var i = 0; i < cls.length; i++) d.classList.add(cls[i]); }}
    try {{
        var stored = {{ style: get('ui-style'), base: get('ui-base-color'), accent: get('ui-accent-color') }};
        var r = null;
        if (resolve) {{ try {{ r = resolve(stored, R); }} catch (e) {{ r = null; }} }}
        var s = r || stored;

        // Dark / light mode
        var t = get('ui-theme');
        if (t === 'dark' || (t !== 'light' && matchMedia('(prefers-color-scheme:dark)').matches)) {{
            d.classList.add('dark');
        }}

        add(pick(R.styles, s.style, 'style-', R.initial.style));
        add(pick(R.bases, s.base, 'theme-', R.initial.base));
        add(pick(R.accents, s.accent, 'accent-', R.initial.accent));
    }} catch (e) {{}}
}})()"#
    )
}

/// `{"id":["class",…],…}` with every string escaped by [`js_str`].
fn js_class_map<'a>(entries: impl Iterator<Item = (&'a str, Vec<&'a str>)>) -> String {
    let items: Vec<String> = entries
        .map(|(id, classes)| {
            let classes: Vec<String> = classes.into_iter().map(js_str).collect();
            format!("{}:[{}]", js_str(id), classes.join(","))
        })
        .collect();
    format!("{{{}}}", items.join(","))
}

/// A double-quoted JS string literal that is also safe inside `<script>`:
/// everything except `[A-Za-z0-9 _.-]` is `\uXXXX`-escaped.
fn js_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for unit in s.encode_utf16() {
        match char::from_u32(u32::from(unit)) {
            Some(c) if c.is_ascii_alphanumeric() || matches!(c, ' ' | '_' | '.' | '-') => {
                out.push(c)
            }
            _ => out.push_str(&format!("\\u{unit:04x}")),
        }
    }
    out.push('"');
    out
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
/// `localStorage` key `ui-zoom-prevention` (default: **disabled**; only an
/// explicit `"true"` enables it, and blocked storage keeps zoom working). The runtime
/// flag `window.__opsisZoomPrevention` can be toggled programmatically.
///
/// Place in `<head>`.
#[component]
pub fn ZoomPreventionScript() -> impl IntoView {
    let js = r#"(function () {
    var enabled = false;
    try { enabled = localStorage.getItem('ui-zoom-prevention') === 'true'; } catch (e) {}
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    const BRAND: CustomUiStyleDef =
        CustomUiStyleDef::new("brand", "Brand", "brand-ui").extends(UiStyle::Nova);
    const TELIA: CustomBaseColorDef = CustomBaseColorDef::new("telia", "Telia", "theme-telia");

    /// Runs `js` against stubbed `localStorage`/`matchMedia`/`<html>` and
    /// returns the resulting class list, or `None` when node is unavailable.
    fn run(js: &str, storage: &[(&str, &str)], prefers_dark: bool) -> Option<Vec<String>> {
        let items: Vec<String> = storage
            .iter()
            .map(|(k, v)| format!("{}:{}", js_str(k), js_str(v)))
            .collect();
        let harness = format!(
            r#"var store = {{{}}};
var cls = [];
globalThis.localStorage = {{ getItem: function (k) {{ return Object.prototype.hasOwnProperty.call(store, k) ? store[k] : null; }} }};
globalThis.matchMedia = function () {{ return {{ matches: {} }}; }};
globalThis.document = {{ documentElement: {{ classList: {{ add: function (c) {{ cls.push(c); }} }} }} }};
{};
console.log(JSON.stringify(cls));"#,
            items.join(","),
            prefers_dark,
            js
        );
        let out = match Command::new("node").arg("-e").arg(harness).output() {
            Ok(out) => out,
            Err(_) => {
                eprintln!("node not available; skipping ThemeScript behaviour check");
                return None;
            }
        };
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let text = String::from_utf8(out.stdout).unwrap();
        Some(
            text.trim()
                .trim_matches(['[', ']'])
                .split(',')
                .filter(|s| !s.is_empty())
                .map(|s| s.trim_matches('"').to_owned())
                .collect(),
        )
    }

    fn default_js() -> String {
        theme_script_js(Appearance::default(), &[], &[], &[], None)
    }

    #[test]
    fn legacy_script_keeps_naming_convention() {
        let js = default_js();
        let Some(cls) = run(&js, &[], false) else {
            return;
        };
        assert_eq!(cls, ["style-nova"]);
        let stored = [
            ("ui-style", "mira"),
            ("ui-theme", "dark"),
            ("ui-base-color", "telia"),
            ("ui-accent-color", "blue"),
        ];
        let cls = run(&js, &stored, false).unwrap();
        assert_eq!(cls, ["dark", "style-mira", "theme-telia", "accent-blue"]);
        let cls = run(
            &js,
            &[("ui-style", "x\" onload"), ("ui-base-color", "neutral")],
            true,
        );
        assert_eq!(cls.unwrap(), ["dark", "style-nova"]);
    }

    #[test]
    fn registry_maps_custom_classes_and_defaults() {
        let initial = Appearance::new(
            UiStyle::Custom(BRAND),
            BaseColor::Custom(TELIA),
            AccentColor::Default,
        );
        let js = theme_script_js(initial, &[BRAND], &[TELIA], &[], None);
        let Some(cls) = run(&js, &[], false) else {
            return;
        };
        assert_eq!(cls, ["brand-ui", "style-nova", "theme-telia"]);
        let cls = run(
            &js,
            &[
                ("ui-style", "mira"),
                ("ui-base-color", "unknown"),
                ("ui-accent-color", "blue"),
            ],
            false,
        );
        assert_eq!(cls.unwrap(), ["style-mira", "theme-telia", "accent-blue"]);
    }

    #[test]
    fn resolver_output_is_validated_against_the_registry() {
        let resolver = "function (stored, r) { return stored.style === 'lyra' ? { style: 'brand', base: 'telia', accent: 'evil x' } : null; }";
        let js = theme_script_js(
            Appearance::default(),
            &[BRAND],
            &[TELIA],
            &[],
            Some(resolver),
        );
        let Some(cls) = run(&js, &[("ui-style", "lyra")], false) else {
            return;
        };
        assert_eq!(cls, ["brand-ui", "style-nova", "theme-telia"]);
        let cls = run(&js, &[("ui-style", "mira")], false).unwrap();
        assert_eq!(cls, ["style-mira"]);
        let throwing = theme_script_js(
            Appearance::default(),
            &[],
            &[],
            &[],
            Some("function () { throw 1; }"),
        );
        assert_eq!(
            run(&throwing, &[("ui-style", "vega")], false).unwrap(),
            ["style-vega"]
        );
    }

    #[test]
    fn strings_are_escaped_for_script_context() {
        assert_eq!(js_str("a-b_c.d 1"), "\"a-b_c.d 1\"");
        assert_eq!(
            js_str("</script>\"'"),
            "\"\\u003c\\u002fscript\\u003e\\u0022\\u0027\""
        );
    }

    #[test]
    #[should_panic(expected = "must not contain")]
    fn resolver_cannot_close_the_script() {
        theme_script_js(
            Appearance::default(),
            &[],
            &[],
            &[],
            Some("function () {} </SCRIPT>"),
        );
    }
}
