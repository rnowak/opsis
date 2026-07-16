use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

use super::use_escape_dismiss::FOCUSABLE_SELECTOR;

/// Auto-focus the first focusable element within a container when `active`
/// becomes true.
///
/// Uses `requestAnimationFrame` to ensure the DOM is painted before attempting
/// focus, which is required when the container is conditionally rendered
/// (e.g. inside `<Show>`).
///
/// `container_selector` is a CSS selector that identifies the container element
/// (e.g. `[data-slot='dialog-content']`).
pub fn use_auto_focus(container_selector: &'static str, active: Signal<bool>) {
    Effect::new(move |_| {
        if active.get() {
            request_animation_frame(move || {
                if let Ok(Some(content)) = document().query_selector(container_selector)
                    && let Ok(focusables) = content.query_selector_all(FOCUSABLE_SELECTOR)
                {
                    for i in 0..focusables.length() {
                        if let Some(el) = focusables.item(i)
                            && let Ok(html_el) = el.dyn_into::<web_sys::HtmlElement>()
                        {
                            let _ = html_el.focus();
                            break;
                        }
                    }
                }
            });
        }
    });
}
