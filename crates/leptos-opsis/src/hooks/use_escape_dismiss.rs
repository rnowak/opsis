use leptos::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

/// The focusable element selector used throughout opsis for keyboard navigation.
pub const FOCUSABLE_SELECTOR: &str = "a[href], button:not(:disabled), input:not(:disabled), \
     select:not(:disabled), textarea:not(:disabled), \
     [tabindex]:not([tabindex='-1'])";

// -- Dismiss stack --------------------------------------------------------

// A LIFO stack of dismiss handlers. When Escape is pressed, only the topmost
// active handler fires. This prevents nested overlays (e.g., Dialog → Dropdown)
// from all closing simultaneously.
// Uses thread_local + RefCell since WASM is single-threaded.
thread_local! {
    static DISMISS_STACK: RefCell<Vec<DismissEntry>> = const { RefCell::new(Vec::new()) };
}

/// Monotonically increasing ID for dismiss entries.
static DISMISS_COUNTER: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

struct DismissEntry {
    id: u32,
    active: Signal<bool>,
    dismiss: Rc<dyn Fn()>,
}

/// Registers the global keydown listener once (first call only).
fn ensure_global_escape_listener() {
    use std::sync::atomic::{AtomicBool, Ordering};
    static REGISTERED: AtomicBool = AtomicBool::new(false);

    if REGISTERED.swap(true, Ordering::SeqCst) {
        return;
    }

    let _ = window_event_listener(leptos::ev::keydown, move |e: leptos::ev::KeyboardEvent| {
        if e.key() != "Escape" {
            return;
        }
        // Find the topmost active entry — clone its dismiss fn before calling
        // (the callback may modify the stack via on_cleanup).
        let dismiss_fn = DISMISS_STACK.with(|stack| {
            let stack = stack.borrow();
            stack
                .iter()
                .rev()
                .find(|entry| entry.active.try_get_untracked().unwrap_or(false))
                .map(|entry| Rc::clone(&entry.dismiss))
        });
        if let Some(f) = dismiss_fn {
            f();
        }
    });
}

/// Dismiss on Escape key via a layered dismiss stack.
///
/// When multiple overlays are open (e.g., Dialog with a Dropdown inside),
/// only the topmost active layer dismisses on Escape. This prevents all
/// layers from closing simultaneously.
///
/// Calls `on_dismiss` when Escape is pressed and this is the topmost active
/// entry in the dismiss stack.
///
/// Automatically cleaned up when the owning reactive scope is disposed.
pub fn use_escape_dismiss(active: Signal<bool>, on_dismiss: impl Fn() + 'static) {
    ensure_global_escape_listener();

    let id = DISMISS_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    DISMISS_STACK.with(|stack| {
        stack.borrow_mut().push(DismissEntry {
            id,
            active,
            dismiss: Rc::new(on_dismiss),
        });
    });

    on_cleanup(move || {
        DISMISS_STACK.with(|stack| {
            stack.borrow_mut().retain(|e| e.id != id);
        });
    });
}
