use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

/// Manages focus save/restore around an overlay component.
///
/// When `active` transitions to `true`, saves the currently focused element.
/// When `active` transitions to `false`, restores focus to the saved element
/// using `requestAnimationFrame` to ensure DOM cleanup completes first
/// (required for reliable WebKit behavior).
pub fn use_focus_restore(active: Signal<bool>) {
    let prev_focus: StoredValue<Option<web_sys::HtmlElement>> = StoredValue::new(None);

    Effect::new(move |_| {
        if active.get() {
            let focused = document()
                .active_element()
                .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok());
            prev_focus.set_value(focused);
        } else {
            if let Some(el) = prev_focus.get_value() {
                request_animation_frame(move || {
                    if el.is_connected() {
                        let _ = el.focus();
                    }
                });
            }
        }
    });
}
