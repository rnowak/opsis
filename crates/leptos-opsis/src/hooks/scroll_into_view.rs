//! Scroll-into-view utility for focused list items.
//!
//! When keyboard navigation or typeahead focuses an item that's off-screen
//! within a scrollable container, this ensures the item scrolls into view.

use leptos::wasm_bindgen::JsCast;
use leptos::web_sys;

/// Scrolls an element into view within its scroll container using
/// `scrollIntoView({ block: "nearest" })` for minimal disruption.
///
/// Call this after focusing or highlighting an element in a scrollable list.
pub fn scroll_into_view(el: &web_sys::HtmlElement) {
    // Use scrollIntoView with options for minimal scroll
    let options = web_sys::ScrollIntoViewOptions::new();
    options.set_block(web_sys::ScrollLogicalPosition::Nearest);
    options.set_inline(web_sys::ScrollLogicalPosition::Nearest);
    el.scroll_into_view_with_scroll_into_view_options(&options);
}

/// Scrolls the given element into view only if it's within a container
/// that clips overflow (i.e., the element isn't fully visible).
/// This variant avoids calling scrollIntoView when the element is already
/// visible, preventing unnecessary scroll jumps.
pub fn scroll_into_view_if_needed(el: &web_sys::HtmlElement) {
    // Find the scrollable parent
    let Some(parent) = find_scroll_parent(el) else {
        return;
    };

    let parent_rect = parent.get_bounding_client_rect();
    let el_rect = el.get_bounding_client_rect();

    // Check if element is outside the visible area of the scroll parent
    let above = el_rect.top() < parent_rect.top();
    let below = el_rect.bottom() > parent_rect.bottom();

    if above || below {
        let options = web_sys::ScrollIntoViewOptions::new();
        options.set_block(web_sys::ScrollLogicalPosition::Nearest);
        options.set_inline(web_sys::ScrollLogicalPosition::Nearest);
        el.scroll_into_view_with_scroll_into_view_options(&options);
    }
}

/// Walk up the DOM to find the nearest scrollable ancestor.
fn find_scroll_parent(el: &web_sys::HtmlElement) -> Option<web_sys::HtmlElement> {
    let mut current = el.parent_element();
    while let Some(parent) = current {
        let html_el: &web_sys::HtmlElement = parent.unchecked_ref();
        // Check if element has overflow scrolling
        if html_el.scroll_height() > html_el.client_height() {
            return Some(html_el.clone());
        }
        current = parent.parent_element();
    }
    None
}
