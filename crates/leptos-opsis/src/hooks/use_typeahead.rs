//! Typeahead search for list-based components (Select, Dropdown Menu).
//!
//! When the user types printable characters while a list is focused,
//! focus jumps to the first matching item. Characters accumulate for
//! rapid multi-char matching (e.g., "ca" → "California"). The buffer
//! resets after a configurable delay (default 500ms).

use leptos::wasm_bindgen::JsCast;
use leptos::web_sys;
use std::cell::RefCell;
use std::rc::Rc;

/// Default buffer reset delay in milliseconds.
const TYPEAHEAD_DELAY_MS: i32 = 500;

/// Shared typeahead state.
///
/// Create one per component instance (via `TypeaheadState::new()`), then call
/// `handle_key` from the component's keydown handler.
#[derive(Clone)]
pub struct TypeaheadState {
    inner: Rc<RefCell<TypeaheadInner>>,
}

struct TypeaheadInner {
    buffer: String,
    timer_id: Option<i32>,
    /// Keeps the scheduled callback alive; dropped when the timer fires,
    /// is replaced, or the state is cleared.
    timer_cb: Option<wasm_bindgen::closure::Closure<dyn FnMut()>>,
}

/// A typeahead key is exactly one Unicode scalar that is not a control char.
fn is_typeahead_char(key: &str) -> bool {
    let mut chars = key.chars();
    matches!((chars.next(), chars.next()), (Some(c), None) if !c.is_control())
}

/// Repeating one character ("a", "aa", "aaa") cycles through matches
/// instead of narrowing the prefix.
fn cycle_char(query: &str) -> Option<&str> {
    let first = query.chars().next()?;
    query
        .chars()
        .all(|c| c == first)
        .then(|| &query[..first.len_utf8()])
}

impl Default for TypeaheadState {
    fn default() -> Self {
        Self::new()
    }
}

impl TypeaheadState {
    pub fn new() -> Self {
        Self {
            inner: Rc::new(RefCell::new(TypeaheadInner {
                buffer: String::new(),
                timer_id: None,
                timer_cb: None,
            })),
        }
    }

    /// Cancel the pending reset timer and clear the buffer. Call from
    /// `on_cleanup` of the owning component.
    pub fn clear(&self) {
        let mut inner = self.inner.borrow_mut();
        if let (Some(id), Some(w)) = (inner.timer_id.take(), web_sys::window()) {
            w.clear_timeout_with_handle(id);
        }
        inner.timer_cb = None;
        inner.buffer.clear();
    }

    /// Process a keydown event for typeahead.
    ///
    /// - `key`: the `KeyboardEvent.key()` value.
    /// - `container`: the DOM element containing the list items.
    /// - `item_selector`: CSS selector for navigable items (e.g., `[role='option']`).
    ///
    /// Returns `true` if the key was consumed by typeahead (i.e., was a single
    /// printable character), `false` otherwise.
    pub fn handle_key(
        &self,
        key: &str,
        container: &web_sys::HtmlElement,
        item_selector: &str,
    ) -> bool {
        // Only handle single printable characters (not modifiers, arrows, etc.)
        if !is_typeahead_char(key) {
            return false;
        }

        let ch = key.to_lowercase();
        let state = self.inner.clone();

        // Clear any existing timeout
        {
            let mut inner = state.borrow_mut();
            if let Some(id) = inner.timer_id.take() {
                web_sys::window().unwrap().clear_timeout_with_handle(id);
            }
            inner.timer_cb = None;
        }

        // Append character to buffer
        {
            let mut inner = state.borrow_mut();
            inner.buffer.push_str(&ch);
        }

        // Set new timeout to clear buffer
        let state_for_timeout = state.clone();
        let cb = wasm_bindgen::closure::Closure::<dyn FnMut()>::new(move || {
            let mut inner = state_for_timeout.borrow_mut();
            inner.buffer.clear();
            inner.timer_id = None;
            // Dropping the closure from inside its own invocation is unsafe;
            // it is released on the next key press or `clear()`.
        });
        let timer_id = web_sys::window()
            .unwrap()
            .set_timeout_with_callback_and_timeout_and_arguments_0(
                cb.as_ref().unchecked_ref(),
                TYPEAHEAD_DELAY_MS,
            )
            .unwrap_or(0);

        {
            let mut inner = state.borrow_mut();
            inner.timer_id = Some(timer_id);
            inner.timer_cb = Some(cb);
        }

        // Search items for match
        let buffer = state.borrow().buffer.clone();
        self.focus_matching_item(container, item_selector, &buffer);

        true
    }

    /// Find and focus the first item whose text content starts with `query`.
    /// If the current item already matches, search forward from the next item
    /// (cycling) to allow single-char repeated presses to cycle through matches.
    fn focus_matching_item(
        &self,
        container: &web_sys::HtmlElement,
        item_selector: &str,
        query: &str,
    ) {
        let Ok(items) = container.query_selector_all(item_selector) else {
            return;
        };
        let len = items.length();
        if len == 0 {
            return;
        }

        let active = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.active_element());

        // Find current index
        let current_idx = active
            .as_ref()
            .and_then(|a| (0..len).find(|&i| items.item(i).as_ref() == Some(a.as_ref())));

        // For single-char queries, start searching from the item AFTER current
        // to allow cycling through items that start with the same letter.
        let cycle = cycle_char(query);
        let query = cycle.unwrap_or(query);
        let start = if cycle.is_some() {
            current_idx.map_or(0, |i| (i + 1) % len)
        } else {
            0
        };

        // Search from start, wrapping around
        for offset in 0..len {
            let idx = (start + offset) % len;
            if let Some(node) = items.item(idx) {
                let text = node
                    .text_content()
                    .unwrap_or_default()
                    .trim()
                    .to_lowercase();
                if text.starts_with(query) {
                    if let Ok(el) = node.dyn_into::<web_sys::HtmlElement>() {
                        let _ = el.focus();
                        crate::hooks::scroll_into_view_if_needed(&el);
                    }
                    return;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_single_unicode_scalars() {
        assert!(is_typeahead_char("a"));
        assert!(is_typeahead_char("å"));
        assert!(is_typeahead_char("ø"));
        assert!(!is_typeahead_char("Enter"));
        assert!(!is_typeahead_char(""));
        assert!(!is_typeahead_char("\n"));
    }

    #[test]
    fn repeated_character_cycles() {
        assert_eq!(cycle_char("å"), Some("å"));
        assert_eq!(cycle_char("ååå"), Some("å"));
        assert_eq!(cycle_char("ca"), None);
    }
}
