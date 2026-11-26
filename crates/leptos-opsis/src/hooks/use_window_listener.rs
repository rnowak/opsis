use leptos::prelude::*;

/// Register a typed window event listener that is removed when the owning
/// reactive scope is disposed.
///
/// `WindowListenerHandle` has no `Drop` implementation, so merely dropping it
/// leaves the listener attached. Handlers must still use checked signal access
/// (`try_get_untracked` / `try_set`) for values owned by a different scope.
pub fn use_window_listener<E>(event: E, cb: impl Fn(E::EventType) + 'static)
where
    E: leptos::ev::EventDescriptor + 'static,
    E::EventType: leptos::wasm_bindgen::JsCast + 'static,
{
    let handle = window_event_listener(event, cb);
    on_cleanup(move || handle.remove());
}

/// Attach a listener to any DOM target and remove it (with the same capture
/// flag) when the current reactive owner is cleaned up or re-runs.
pub fn use_event_listener(
    target: web_sys::EventTarget,
    event: &'static str,
    capture: bool,
    handler: impl Fn(web_sys::Event) + 'static,
) {
    use leptos::__reexports::send_wrapper::SendWrapper;
    use leptos::wasm_bindgen::JsCast;
    use leptos::wasm_bindgen::closure::Closure;

    let closure = Closure::<dyn Fn(web_sys::Event)>::new(handler);
    let _ = target.add_event_listener_with_callback_and_bool(
        event,
        closure.as_ref().unchecked_ref(),
        capture,
    );
    let held = SendWrapper::new((target, closure));
    on_cleanup(move || {
        let (target, closure) = held.take();
        let _ = target.remove_event_listener_with_callback_and_bool(
            event,
            closure.as_ref().unchecked_ref(),
            capture,
        );
    });
}
