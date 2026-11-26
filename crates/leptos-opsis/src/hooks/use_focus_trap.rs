use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

use super::use_escape_dismiss::FOCUSABLE_SELECTOR;

/// Handles a Tab keydown event to trap focus within a container element.
///
/// Call this from an `on:keydown` handler on the container. It intercepts
/// Tab and Shift+Tab to cycle focus among focusable descendants:
/// - Tab on the last focusable wraps to the first
/// - Shift+Tab on the first focusable wraps to the last
/// - If focus is not inside the container, redirects to first/last element
/// - If no focusable elements exist, Tab is swallowed entirely
///
/// Returns `true` if the event was handled (and default was prevented).
pub fn handle_focus_trap(e: &leptos::ev::KeyboardEvent) -> bool {
    if e.key() != "Tab" {
        return false;
    }

    let Some(content) = e
        .current_target()
        .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
    else {
        return false;
    };

    let Ok(nodes) = content.query_selector_all(FOCUSABLE_SELECTOR) else {
        return false;
    };

    let len = nodes.length();
    if len == 0 {
        e.prevent_default();
        return true;
    }

    let active = document().active_element();

    // Check if the currently focused element is inside the container.
    // If not, redirect focus into the container.
    let active_inside = active.as_ref().is_some_and(|a| content.contains(Some(a)));

    if !active_inside {
        e.prevent_default();
        let target_idx = if e.shift_key() { len - 1 } else { 0 };
        if let Some(el) = nodes.item(target_idx)
            && let Ok(h) = el.dyn_into::<web_sys::HtmlElement>()
        {
            let _ = h.focus();
        }
        return true;
    }

    if e.shift_key() {
        // Shift+Tab on first element → wrap to last
        if active.as_ref()
            == nodes
                .item(0)
                .and_then(|n| n.dyn_into::<web_sys::Element>().ok())
                .as_ref()
        {
            e.prevent_default();
            if let Some(el) = nodes.item(len - 1)
                && let Ok(h) = el.dyn_into::<web_sys::HtmlElement>()
            {
                let _ = h.focus();
            }
            return true;
        }
    } else {
        // Tab on last element → wrap to first
        if active.as_ref()
            == nodes
                .item(len - 1)
                .and_then(|n| n.dyn_into::<web_sys::Element>().ok())
                .as_ref()
        {
            e.prevent_default();
            if let Some(el) = nodes.item(0)
                && let Ok(h) = el.dyn_into::<web_sys::HtmlElement>()
            {
                let _ = h.focus();
            }
            return true;
        }
    }

    false
}

thread_local! {
    static MODAL_STACK: std::cell::RefCell<Vec<u64>> = const { std::cell::RefCell::new(Vec::new()) };
    static NEXT_MODAL: std::cell::Cell<u64> = const { std::cell::Cell::new(1) };
}

/// Keep focus inside an open modal (second layer of the focus trap, next to
/// [`handle_focus_trap`]).
///
/// Open modals form a stack ordered by *activation*, so with stacked
/// Dialog/Sheet only the most recently opened one redirects stray focus back
/// into its own `content`, regardless of DOM order.
pub fn use_modal_focus_guard(open: Signal<bool>, content: NodeRef<leptos::html::Div>) {
    let token: StoredValue<Option<u64>> = StoredValue::new(None);

    let release = move || {
        if let Some(Some(t)) = token.try_update_value(|t| t.take()) {
            MODAL_STACK.with_borrow_mut(|s| s.retain(|x| *x != t));
        }
    };

    Effect::new(move |_| {
        if open.get() {
            if token.try_get_value().flatten().is_none() {
                let t = NEXT_MODAL.with(|n| {
                    let t = n.get();
                    n.set(t + 1);
                    t
                });
                MODAL_STACK.with_borrow_mut(|s| s.push(t));
                token.try_set_value(Some(t));
            }
        } else {
            release();
        }
    });
    on_cleanup(release);

    super::use_window_listener(leptos::ev::focusin, move |_| {
        let Some(me) = token.try_get_value().flatten() else {
            return;
        };
        if MODAL_STACK.with_borrow(|s| s.last().copied()) != Some(me) {
            return;
        }
        let Some(root) = content.try_get_untracked().flatten() else {
            return;
        };
        let Some(active) = document().active_element() else {
            return;
        };
        if root.contains(Some(&active)) {
            return;
        }
        if let Ok(Some(first)) = root.query_selector(FOCUSABLE_SELECTOR)
            && let Ok(el) = first.dyn_into::<web_sys::HtmlElement>()
        {
            let _ = el.focus();
        }
    });
}
