use leptos::prelude::*;

// -- Orientation ----------------------------------------------------------

#[derive(Default, Clone, Copy, PartialEq)]
pub enum ScrollAreaOrientation {
    #[default]
    Vertical,
    Horizontal,
    Both,
}

// -- Class strings --------------------------------------------------------

// Structural only — CN classes handle orientation-specific scrollbar styling.
// `thin-scrollbar` + `data-scrolling` attribute provide show-on-scroll behavior.
const SCROLL_AREA_BASE: &str = "cn-scroll-area size-full rounded-[inherit] thin-scrollbar";

const SCROLL_AREA_VIEWPORT: &str = "size-full rounded-[inherit] outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-1";

// -- ScrollArea -----------------------------------------------------------

/// A scrollable container with auto-hiding thin scrollbar.
///
/// Uses native scroll with the `thin-scrollbar` CSS utility and
/// toggles `data-scrolling` while the user is scrolling to reveal the thumb.
///
/// ```rust
/// use ui::scroll_area::ScrollArea;
/// view! {
///     <ScrollArea class="h-50 w-87.5 rounded-md border p-4">
///         /* scrollable content */
///     </ScrollArea>
/// }
/// ```
#[component]
pub fn ScrollArea(
    #[prop(optional)] orientation: ScrollAreaOrientation,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let overflow = match orientation {
        ScrollAreaOrientation::Vertical => "overflow-x-hidden overflow-y-auto",
        ScrollAreaOrientation::Horizontal => "overflow-x-auto overflow-y-hidden",
        ScrollAreaOrientation::Both => "overflow-auto",
    };

    let classes = format!("{SCROLL_AREA_BASE} {overflow} {class}");
    let viewport_classes = SCROLL_AREA_VIEWPORT.to_string();

    // Scroll-reveal: set data-scrolling while scrolling, remove after 800ms idle.
    #[allow(unused_variables)]
    let scroll_timeout: StoredValue<Option<i32>> = StoredValue::new(None);

    let on_scroll = move |ev: leptos::ev::Event| {
        #[cfg(feature = "hydrate")]
        {
            use leptos::wasm_bindgen::JsCast;
            if let Some(target) = ev.current_target() {
                let el: &web_sys::HtmlElement = target.unchecked_ref();

                let _ = el.set_attribute("data-scrolling", "");

                // Clear previous timeout.
                if let Some(id) = scroll_timeout.get_value() {
                    web_sys::window().unwrap().clear_timeout_with_handle(id);
                }

                // Clone for the closure.
                let el_clone = el.clone();
                let cb = leptos::wasm_bindgen::closure::Closure::once_into_js(move || {
                    let _ = el_clone.remove_attribute("data-scrolling");
                });
                if let Ok(id) = web_sys::window()
                    .unwrap()
                    .set_timeout_with_callback_and_timeout_and_arguments_0(
                        cb.as_ref().unchecked_ref(),
                        800,
                    )
                {
                    scroll_timeout.set_value(Some(id));
                }
            }
        }
        let _ = ev;
    };

    view! {
        <div
            data-slot="scroll-area"
            class=classes
            on:scroll=on_scroll
        >
            <div data-slot="scroll-area-viewport" class=viewport_classes>
                {children()}
            </div>
        </div>
    }
}

/// Explicit scrollbar orientation marker (API compatibility with shadcn).
///
/// In the shadcn React implementation, `ScrollBar` renders a custom scrollbar
/// track/thumb. In this Leptos port, scrollbar rendering is handled natively
/// via the `thin-scrollbar` CSS utility, so `ScrollBar` is a no-op marker.
///
/// Use `ScrollArea orientation=ScrollAreaOrientation::Horizontal` (or `Both`)
/// instead of adding a `<ScrollBar orientation="horizontal" />` child.
#[component]
pub fn ScrollBar(
    #[prop(optional, into)] _orientation: String,
    #[prop(optional, into)] _class: String,
) -> impl IntoView {
    // No-op — native scrollbar styling handles everything.
}
