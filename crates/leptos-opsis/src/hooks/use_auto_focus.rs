use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

use super::use_escape_dismiss::FOCUSABLE_SELECTOR;

/// Auto-focus the first focusable element inside `content` when `active`
/// becomes true.
///
/// Uses `requestAnimationFrame` so conditionally rendered content (e.g. inside
/// `<Show>`) is mounted first. The lookup is scoped to the owned content
/// element, and a frame that is overtaken by a close/reopen or by disposal
/// does nothing.
pub fn use_auto_focus<E>(content: NodeRef<E>, active: Signal<bool>)
where
    E: leptos::html::ElementType + 'static,
    E::Output: JsCast + Clone + 'static,
{
    let generation = StoredValue::new(0u32);
    Effect::new(move |_| {
        let is_active = active.get();
        let current = generation
            .try_update_value(|g| {
                *g = g.wrapping_add(1);
                *g
            })
            .unwrap_or(0);
        if !is_active {
            return;
        }
        request_animation_frame(move || {
            if generation.try_get_value() != Some(current)
                || !active.try_get_untracked().unwrap_or(false)
            {
                return;
            }
            let Some(root) = content
                .try_get_untracked()
                .flatten()
                .and_then(|el| el.dyn_into::<web_sys::Element>().ok())
            else {
                return;
            };
            if let Ok(focusables) = root.query_selector_all(FOCUSABLE_SELECTOR) {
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
    });
}
