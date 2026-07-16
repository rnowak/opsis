/// Lock body scroll without layout shift.
///
/// When activating, records the scrollbar width and compensates with
/// `padding-right` so the page content doesn't jump when the scrollbar
/// disappears. Restores both properties when deactivating.
pub fn lock_body_scroll() {
    use leptos::prelude::document;

    let Some(body) = document().body() else {
        return;
    };
    let style = body.style();

    // Measure scrollbar width before hiding overflow.
    let scrollbar_width = web_sys::window()
        .and_then(|w| w.inner_width().ok())
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0)
        - document()
            .document_element()
            .map(|el| el.client_width() as f64)
            .unwrap_or(0.0);

    let _ = style.set_property("overflow", "hidden");
    if scrollbar_width > 0.0 {
        let _ = style.set_property("padding-right", &format!("{}px", scrollbar_width as i32));
    }
}

/// Restore body scroll after a scroll lock.
pub fn unlock_body_scroll() {
    use leptos::prelude::document;

    let Some(body) = document().body() else {
        return;
    };
    let style = body.style();
    let _ = style.remove_property("overflow");
    let _ = style.remove_property("padding-right");
}
