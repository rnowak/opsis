use leptos::prelude::*;

/// Dismiss when a pointer event lands outside the given container.
///
/// Attaches a `pointerdown` listener on the document. When the event
/// target is outside `container_ref`, calls `on_outside`. Only active
/// when `active` signal is true.
///
/// Unlike a backdrop div, this does NOT block interaction with elements
/// outside the container — clicks pass through. Use this for tooltips
/// and non-modal overlays. For modal overlays (dropdown, popover, dialog),
/// prefer a backdrop div that prevents click-through.
///
/// Automatically cleaned up when the owning reactive scope is disposed.
pub fn use_click_outside(
    container_ref: NodeRef<leptos::html::Div>,
    active: Signal<bool>,
    on_outside: impl Fn() + 'static,
) {
    use wasm_bindgen::JsCast;

    let handle = window_event_listener(leptos::ev::pointerdown, move |e: web_sys::PointerEvent| {
        if !active.get_untracked() {
            return;
        }
        let Some(container) = container_ref.get_untracked() else {
            return;
        };
        let container_el: &web_sys::HtmlElement = &container;
        if let Some(target) = e.target()
            && let Some(target_node) = target.dyn_ref::<web_sys::Node>()
            && !container_el.contains(Some(target_node))
        {
            on_outside();
        }
    });
    on_cleanup(move || drop(handle));
}
