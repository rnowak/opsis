use leptos::context::Provider;
use leptos::prelude::*;

use crate::button::{Button, ButtonSize, ButtonVariant};
#[cfg(feature = "hydrate")]
use crate::hooks::{handle_focus_trap, use_auto_focus, use_escape_dismiss, use_focus_restore};
use crate::icons::XIcon;

// ---------------------------------------------------------------------------
// Unique ID generation for ARIA attributes
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// Context
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct DialogContext {
    open: RwSignal<bool>,
    on_open_change: Option<Callback<bool>>,
    title_id: StoredValue<String>,
    description_id: StoredValue<String>,
    has_description: RwSignal<bool>,
}

impl DialogContext {
    /// Request the dialog to close. If `on_open_change` is set, the consumer
    /// decides whether to actually update `open`. Otherwise, close directly.
    fn request_open_change(&self, next: bool) {
        if let Some(cb) = self.on_open_change {
            cb.run(next);
        } else {
            self.open.set(next);
        }
    }

    fn request_close(&self) {
        self.request_open_change(false);
    }
}

// ---------------------------------------------------------------------------
// Class strings
// ---------------------------------------------------------------------------

/// Overlay: CN provides animations + backdrop blur. Purely decorative backdrop.
/// Uses `absolute` (not `fixed`) because the wrapper already provides fixed positioning + z-index.
const OVERLAY_BASE: &str = "cn-dialog-overlay absolute inset-0";

/// Content: CN provides animations, colors, sizing, ring, rounding, padding.
/// The defaults CSS sets `fixed top-[50%] left-[50%] translate-x-[-50%] translate-y-[-50%]`
/// for centering — but we use the wrapper's flex centering instead.
/// We override with `relative top-auto left-auto` and `[translate:none]`.
/// IMPORTANT: `translate-x-0 translate-y-0` would produce `translate: 0 0` which
/// still creates a containing block for `position:fixed` descendants (e.g. Select
/// popups inside a Dialog). `[translate:none]` produces `translate: none` which does not.
const CONTENT_BASE: &str =
    "cn-dialog-content relative top-auto left-auto [translate:none] group/dialog-content";

/// Close button: CN provides positioning.
const CLOSE_BASE: &str = "cn-dialog-close";

/// Header: CN provides gap.
const HEADER_BASE: &str = "cn-dialog-header";

/// Footer: CN provides background, negative margin, border, rounding, padding.
const FOOTER_BASE: &str = "cn-dialog-footer";

/// Title: CN provides text size, weight, leading.
const TITLE_BASE: &str = "cn-dialog-title cn-font-heading";

/// Description: CN provides text color and link styling.
const DESCRIPTION_BASE: &str = "cn-dialog-description";

// ---------------------------------------------------------------------------
// Dialog (root)
// ---------------------------------------------------------------------------

/// Root wrapper for a dialog. Provides open/close state to children.
///
/// ```text
/// <Dialog>
///     <DialogTrigger>
///         <Button>"Open"</Button>
///     </DialogTrigger>
///     <DialogContent>
///         <DialogHeader>
///             <DialogTitle>"Title"</DialogTitle>
///             <DialogDescription>"Description"</DialogDescription>
///         </DialogHeader>
///         // ... content ...
///         <DialogFooter>
///             <Button>"Save"</Button>
///         </DialogFooter>
///     </DialogContent>
/// </Dialog>
/// ```
#[component]
pub fn Dialog(
    /// Control open state externally. If omitted, the dialog manages its own state.
    #[prop(optional)]
    open: Option<RwSignal<bool>>,
    /// Intercept open-state changes. When set, close attempts call this instead
    /// of writing `open` directly — the consumer decides whether to allow it.
    #[prop(optional)]
    on_open_change: Option<Callback<bool>>,
    children: Children,
) -> impl IntoView {
    let open = open.unwrap_or_else(|| RwSignal::new(false));
    let id = crate::hooks::use_id("dialog", None);

    // Lock body scroll while any dialog is open.
    #[cfg(feature = "hydrate")]
    {
        crate::hooks::use_scroll_lock(move || open.get());
    }

    let ctx = DialogContext {
        open,
        on_open_change,
        title_id: StoredValue::new(format!("{id}-title")),
        description_id: StoredValue::new(format!("{id}-desc")),
        has_description: RwSignal::new(false),
    };

    view! {
        <Provider value=ctx>
            <div data-slot="dialog" class="contents">
                {children()}
            </div>
        </Provider>
    }
}

// ---------------------------------------------------------------------------
// DialogTrigger
// ---------------------------------------------------------------------------

/// Element that opens the dialog on click.
#[component]
pub fn DialogTrigger(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let ctx = expect_context::<DialogContext>();
    let wrapper_ref = NodeRef::<leptos::html::Span>::new();

    // Put the popup relationship on the actual interactive child, not on
    // the generic display:contents wrapper.
    #[cfg(feature = "hydrate")]
    Effect::new(move |_| {
        let expanded = ctx.open.get();
        if let Some(wrapper) = wrapper_ref.get()
            && let Some(child) = wrapper.first_element_child()
        {
            let _ = child.set_attribute("aria-haspopup", "dialog");
            let _ = child.set_attribute("aria-expanded", if expanded { "true" } else { "false" });
        }
    });

    view! {
        <span
            data-slot="dialog-trigger"
            class=class
            style="display:contents"
            node_ref=wrapper_ref
            on:click=move |_| ctx.request_open_change(true)
        >
            {children()}
        </span>
    }
}

// ---------------------------------------------------------------------------
// DialogContent
// ---------------------------------------------------------------------------

/// The dialog panel including overlay and content area.
///
/// Renders an overlay + centered content box. Closes on overlay click
/// and Escape key.
#[component]
pub fn DialogContent(
    #[prop(optional, into)] class: String,
    /// Extra CSS classes for the overlay wrapper (e.g. to raise z-index).
    #[prop(optional, into)]
    overlay_class: String,
    /// Show the default X close button. Default: true.
    #[prop(default = true)]
    show_close_button: bool,
    children: ChildrenFn,
) -> impl IntoView {
    let ctx = expect_context::<DialogContext>();
    let open = ctx.open;

    let content_classes = format!("{} {}", CONTENT_BASE, class);
    let wrapper_classes = format!(
        "fixed inset-0 z-50 flex items-center justify-center {}",
        overlay_class
    );

    let title_id = ctx.title_id.get_value();

    // Store the element that was focused before the dialog opened so we can
    // restore focus on close.
    #[cfg(feature = "hydrate")]
    {
        use leptos::ev::focusin;
        use leptos::wasm_bindgen::JsCast;

        let open_signal = Signal::derive(move || open.get());
        use_escape_dismiss(open_signal, move || ctx.request_close());
        use_focus_restore(open_signal);
        use_auto_focus("[data-slot='dialog-content']", open_signal);

        // Trap focus within the dialog by intercepting focusin events at
        // window level. If focus moves to an element outside the *topmost*
        // open dialog, redirect it to the first focusable element inside.
        // When multiple dialogs are stacked (e.g. confirm on top of edit),
        // only the topmost one traps — we find it via query_selector_all
        // and take the last match (highest in DOM order = last rendered).
        crate::hooks::use_window_listener(focusin, move |_e: leptos::ev::FocusEvent| {
            if !open.try_get_untracked().unwrap_or(false) {
                return;
            }
            let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
                return;
            };
            let Some(active) = doc.active_element() else {
                return;
            };
            // Find the topmost (last in DOM) open dialog
            let Ok(all) = doc.query_selector_all("[data-slot='dialog-content'][data-state='open']")
            else {
                return;
            };
            let len = all.length();
            if len == 0 {
                return;
            }
            let Some(content) = all.item(len - 1) else {
                return;
            };
            // If focus is already inside the topmost dialog, nothing to do
            if content.contains(Some(&active)) {
                return;
            }
            // Redirect focus to the first focusable element inside
            let content_el: &web_sys::Element = content.unchecked_ref();
            if let Ok(Some(first)) =
                content_el.query_selector(crate::hooks::use_escape_dismiss::FOCUSABLE_SELECTOR)
                && let Ok(el) = first.dyn_into::<web_sys::HtmlElement>()
            {
                let _ = el.focus();
            }
        });
    }

    view! {
        <Show when=move || open.get()>
            // Wrapper — positions overlay and content as siblings.
            // overlay_class (e.g. z-[100]) applies here to raise the whole dialog.
            <div class=wrapper_classes.clone()>
                // Overlay — decorative backdrop, not an ancestor of content
                <div
                    data-slot="dialog-overlay"
                    data-state="open"
                    class=OVERLAY_BASE
                    on:click=move |_| ctx.request_close()
                    aria-hidden="true"
                />
                // Content — focus trap via Tab/Shift+Tab interception
                <div
                    data-slot="dialog-content"
                    data-state="open"
                    class=content_classes.clone()
                    role="dialog"
                    aria-modal="true"
                    aria-labelledby=title_id.clone()
                    aria-describedby=move || ctx.has_description.get().then(|| ctx.description_id.get_value())
                    on:keydown=move |e: leptos::ev::KeyboardEvent| {
                        #[cfg(feature = "hydrate")]
                        { handle_focus_trap(&e); }
                        #[cfg(not(feature = "hydrate"))]
                        let _ = e;
                    }
                >
                    {children()}
                    {show_close_button.then(|| {
                        view! {
                            <div class=CLOSE_BASE>
                                <Button
                                    variant=ButtonVariant::Ghost
                                    size=ButtonSize::IconSm
                                    class="opacity-70 hover:opacity-100"
                                    attr:aria-label="Close"
                                    on:click=move |_| ctx.request_close()
                                >
                                    <XIcon size=14 />
                                    <span class="sr-only">"Close"</span>
                                </Button>
                            </div>
                        }
                    })}
                </div>
            </div>
        </Show>
    }
}

// ---------------------------------------------------------------------------
// DialogHeader
// ---------------------------------------------------------------------------

#[component]
pub fn DialogHeader(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", HEADER_BASE, class);
    view! {
        <div data-slot="dialog-header" class=classes>
            {children()}
        </div>
    }
}

// ---------------------------------------------------------------------------
// DialogFooter
// ---------------------------------------------------------------------------

#[component]
pub fn DialogFooter(
    #[prop(optional, into)] class: String,
    /// Show a built-in "Close" outline button. Default: false.
    #[prop(default = false)]
    show_close_button: bool,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ctx = expect_context::<DialogContext>();
    let classes = format!("{} {}", FOOTER_BASE, class);

    view! {
        <div data-slot="dialog-footer" class=classes>
            {children.map(|c| c())}
            {show_close_button.then(|| {
                view! {
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Default on:click=move |_| ctx.request_close()>
                        "Close"
                    </Button>
                }
            })}
        </div>
    }
}

// ---------------------------------------------------------------------------
// DialogTitle
// ---------------------------------------------------------------------------

#[component]
pub fn DialogTitle(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let ctx = expect_context::<DialogContext>();
    let classes = format!("{} {}", TITLE_BASE, class);
    view! {
        <h2 data-slot="dialog-title" id=ctx.title_id.get_value() class=classes>
            {children()}
        </h2>
    }
}

// ---------------------------------------------------------------------------
// DialogDescription
// ---------------------------------------------------------------------------

#[component]
pub fn DialogDescription(
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<DialogContext>();
    let classes = format!("{} {}", DESCRIPTION_BASE, class);
    ctx.has_description.set(true);
    on_cleanup(move || {
        let _ = ctx.has_description.try_set(false);
    });
    view! {
        <p data-slot="dialog-description" id=ctx.description_id.get_value() class=classes>
            {children()}
        </p>
    }
}

// ---------------------------------------------------------------------------
// DialogClose
// ---------------------------------------------------------------------------

/// A wrapper that closes the dialog when its child is clicked.
/// Use for custom close buttons within the dialog content.
///
/// Renders a `display:contents` wrapper that handles clicks bubbling from its
/// child; wrap an interactive control such as `Button` (a nested `<button>`
/// would be invalid HTML).
#[component]
pub fn DialogClose(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let ctx = expect_context::<DialogContext>();

    view! {
        <span
            data-slot="dialog-close"
            class=class
            style="display:contents"
            on:click=move |_| ctx.request_close()
        >
            {children()}
        </span>
    }
}
