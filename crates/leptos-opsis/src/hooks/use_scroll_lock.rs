use leptos::prelude::*;
use std::cell::RefCell;

/// Snapshot of one inline style property (value + priority).
#[derive(Clone, Default)]
struct Inline {
    value: String,
    priority: String,
}

#[derive(Default)]
struct LockState {
    count: u32,
    overflow: Inline,
    padding_right: Inline,
}

thread_local! {
    static LOCK: RefCell<LockState> = RefCell::new(LockState::default());
}

fn snapshot(style: &web_sys::CssStyleDeclaration, name: &str) -> Inline {
    Inline {
        value: style.get_property_value(name).unwrap_or_default(),
        priority: style.get_property_priority(name),
    }
}

fn restore(style: &web_sys::CssStyleDeclaration, name: &str, saved: &Inline) {
    if saved.value.is_empty() {
        let _ = style.remove_property(name);
    } else {
        let _ = style.set_property_with_priority(name, &saved.value, &saved.priority);
    }
}

/// Acquire a shared body scroll lock. Every call must be paired with exactly
/// one [`unlock_body_scroll`]; prefer [`use_scroll_lock`], which does so
/// per component instance.
///
/// The first holder records the body's original inline `overflow` and
/// `padding-right` and compensates for the vanished scrollbar; the last
/// release restores them exactly.
pub fn lock_body_scroll() {
    let Some(body) = document().body() else {
        return;
    };
    LOCK.with_borrow_mut(|state| {
        if state.count == 0 {
            let style = body.style();
            state.overflow = snapshot(&style, "overflow");
            state.padding_right = snapshot(&style, "padding-right");

            let scrollbar_width = web_sys::window()
                .and_then(|w| w.inner_width().ok())
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0)
                - document()
                    .document_element()
                    .map(|el| el.client_width() as f64)
                    .unwrap_or(0.0);

            let base_padding = web_sys::window()
                .and_then(|w| w.get_computed_style(&body).ok().flatten())
                .and_then(|cs| cs.get_property_value("padding-right").ok())
                .and_then(|v| v.trim_end_matches("px").parse::<f64>().ok())
                .unwrap_or(0.0);

            let _ = style.set_property("overflow", "hidden");
            if scrollbar_width > 0.0 {
                let _ = style.set_property(
                    "padding-right",
                    &format!("{}px", (base_padding + scrollbar_width).round() as i32),
                );
            }
        }
        state.count += 1;
    });
}

/// Release one hold taken by [`lock_body_scroll`]; restores the original
/// inline styles when the last hold is released.
pub fn unlock_body_scroll() {
    LOCK.with_borrow_mut(|state| {
        if state.count == 0 {
            return;
        }
        state.count -= 1;
        if state.count > 0 {
            return;
        }
        if let Some(body) = document().body() {
            let style = body.style();
            restore(&style, "overflow", &state.overflow);
            restore(&style, "padding-right", &state.padding_right);
        }
    });
}

/// Hold the body scroll lock while `active` is true.
///
/// Ownership is per call: this instance releases only its own hold, so a
/// closed sibling can never unlock a modal that is still open, and the hold
/// is released when the owning scope is disposed.
pub fn use_scroll_lock(active: impl Fn() -> bool + 'static) {
    use leptos::__reexports::send_wrapper::SendWrapper;
    use std::cell::Cell;
    use std::rc::Rc;

    let held = Rc::new(Cell::new(false));
    let held_effect = held.clone();
    Effect::new(move |_| {
        let want = active();
        if want && !held_effect.get() {
            lock_body_scroll();
            held_effect.set(true);
        } else if !want && held_effect.get() {
            unlock_body_scroll();
            held_effect.set(false);
        }
    });

    let held = SendWrapper::new(held);
    on_cleanup(move || {
        if held.replace(false) {
            unlock_body_scroll();
        }
    });
}
