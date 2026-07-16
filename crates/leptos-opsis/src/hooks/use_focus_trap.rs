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
