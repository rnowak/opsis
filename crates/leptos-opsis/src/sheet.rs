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
// Side variant
// ---------------------------------------------------------------------------

#[derive(Default, Clone, Copy, PartialEq)]
pub enum SheetSide {
    Top,
    #[default]
    Right,
    Bottom,
    Left,
}

impl SheetSide {
    /// The value for the `data-side` attribute, used by CN classes for positioning.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Right => "right",
            Self::Bottom => "bottom",
            Self::Left => "left",
        }
    }

    /// Slide-in animation classes (enter only — exit not visible with `<Show>`).
    fn animation_classes(&self) -> &'static str {
        match self {
            Self::Top => "animate-in slide-in-from-top",
            Self::Right => "animate-in slide-in-from-right",
            Self::Bottom => "animate-in slide-in-from-bottom",
            Self::Left => "animate-in slide-in-from-left",
        }
    }
}

// ---------------------------------------------------------------------------
// Context
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct SheetContext {
    open: RwSignal<bool>,
    on_open_change: Option<Callback<bool>>,
    title_id: StoredValue<String>,
    description_id: StoredValue<String>,
    has_description: RwSignal<bool>,
}

impl SheetContext {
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

/// Overlay: CN provides backdrop blur + bg tint.
const OVERLAY_BASE: &str = "cn-sheet-overlay fixed inset-0 z-50";

/// Content: CN provides positioning, sizing, colors, borders per data-side.
/// Animation classes are added per-side at runtime.
const CONTENT_BASE: &str = "cn-sheet-content outline-none duration-300";

/// Close button: CN provides absolute positioning (top-3 right-3).
const CLOSE_BASE: &str = "cn-sheet-close";

/// Header: CN provides gap + padding.
const HEADER_BASE: &str = "cn-sheet-header flex flex-col";

/// Footer: CN provides gap + padding + mt-auto.
const FOOTER_BASE: &str = "cn-sheet-footer mt-auto flex flex-col";

/// Title: CN provides text size, weight, color.
const TITLE_BASE: &str = "cn-sheet-title cn-font-heading";

/// Description: CN provides text-sm, muted color.
const DESCRIPTION_BASE: &str = "cn-sheet-description";

// ---------------------------------------------------------------------------
// Sheet (root)
// ---------------------------------------------------------------------------

/// A panel that slides in from a screen edge, built on the same overlay
/// pattern as Dialog.
///
/// ```text
/// <Sheet>
///     <SheetTrigger>
///         <Button>"Open"</Button>
///     </SheetTrigger>
///     <SheetContent side=SheetSide::Right>
///         <SheetHeader>
///             <SheetTitle>"Edit profile"</SheetTitle>
///             <SheetDescription>"Make changes here."</SheetDescription>
///         </SheetHeader>
///         // ... content ...
///         <SheetFooter>
///             <Button>"Save"</Button>
///         </SheetFooter>
///     </SheetContent>
/// </Sheet>
/// ```
#[component]
pub fn Sheet(
    /// Control open state externally. If omitted, the sheet manages its own state.
    #[prop(optional)]
    open: Option<RwSignal<bool>>,
    /// Intercept open-state changes. When set, close attempts call this instead
    /// of writing `open` directly.
    #[prop(optional)]
    on_open_change: Option<Callback<bool>>,
    children: Children,
) -> impl IntoView {
    let open = open.unwrap_or_else(|| RwSignal::new(false));
    let id = crate::hooks::use_id("sheet", None);
    let ctx = SheetContext {
        open,
        on_open_change,
        title_id: StoredValue::new(format!("{id}-title")),
        description_id: StoredValue::new(format!("{id}-desc")),
        has_description: RwSignal::new(false),
    };

    // Lock body scroll while sheet is open.
    #[cfg(feature = "hydrate")]
    {
        crate::hooks::use_scroll_lock(move || open.get());
    }

    view! {
        <Provider value=ctx>
            <div data-slot="sheet" class="contents">
                {children()}
            </div>
        </Provider>
    }
}

// ---------------------------------------------------------------------------
// SheetTrigger
// ---------------------------------------------------------------------------

#[component]
pub fn SheetTrigger(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let ctx = expect_context::<SheetContext>();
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
            data-slot="sheet-trigger"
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
// SheetContent
// ---------------------------------------------------------------------------

/// The sheet panel including overlay and content area.
/// Slides in from the edge specified by `side` (default: right).
#[component]
pub fn SheetContent(
    #[prop(optional)] side: SheetSide,
    #[prop(optional, into)] class: String,
    /// Show the default X close button. Default: true.
    #[prop(default = true)]
    show_close_button: bool,
    children: ChildrenFn,
) -> impl IntoView {
    let ctx = expect_context::<SheetContext>();
    let open = ctx.open;

    let content_classes = format!("{} {} {}", CONTENT_BASE, side.animation_classes(), class,);
    let side_str = side.as_str();

    let title_id = ctx.title_id.get_value();

    let content_ref = NodeRef::<leptos::html::Div>::new();

    // Store previously focused element to restore on close.
    #[cfg(feature = "hydrate")]
    {
        let open_signal = Signal::derive(move || open.get());
        use_escape_dismiss(open_signal, move || ctx.request_close());
        use_focus_restore(open_signal);
        use_auto_focus(content_ref, open_signal);
        crate::hooks::use_modal_focus_guard(open_signal, content_ref);
    }

    view! {
        <Show when=move || open.get()>
            // Overlay — full-screen backdrop
            <div
                data-slot="sheet-overlay"
                data-state="open"
                class=OVERLAY_BASE
                on:click=move |_| ctx.request_close()
                aria-hidden="true"
            />
            // Content panel
            <div
                node_ref=content_ref
                data-slot="sheet-content"
                data-state="open"
                data-side=side_str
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
        </Show>
    }
}

// ---------------------------------------------------------------------------
// SheetHeader
// ---------------------------------------------------------------------------

#[component]
pub fn SheetHeader(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", HEADER_BASE, class);
    view! {
        <div data-slot="sheet-header" class=classes>
            {children()}
        </div>
    }
}

// ---------------------------------------------------------------------------
// SheetFooter
// ---------------------------------------------------------------------------

#[component]
pub fn SheetFooter(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", FOOTER_BASE, class);
    view! {
        <div data-slot="sheet-footer" class=classes>
            {children()}
        </div>
    }
}

// ---------------------------------------------------------------------------
// SheetTitle
// ---------------------------------------------------------------------------

#[component]
pub fn SheetTitle(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let ctx = expect_context::<SheetContext>();
    let classes = format!("{} {}", TITLE_BASE, class);
    view! {
        <h2 data-slot="sheet-title" id=ctx.title_id.get_value() class=classes>
            {children()}
        </h2>
    }
}

// ---------------------------------------------------------------------------
// SheetDescription
// ---------------------------------------------------------------------------

#[component]
pub fn SheetDescription(
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<SheetContext>();
    let classes = format!("{} {}", DESCRIPTION_BASE, class);
    ctx.has_description.set(true);
    on_cleanup(move || {
        let _ = ctx.has_description.try_set(false);
    });
    view! {
        <p data-slot="sheet-description" id=ctx.description_id.get_value() class=classes>
            {children()}
        </p>
    }
}

// ---------------------------------------------------------------------------
// SheetClose
// ---------------------------------------------------------------------------

/// A wrapper that closes the sheet when its child is clicked. Wrap an
/// interactive control such as `Button`; the wrapper itself is not a button.
#[component]
pub fn SheetClose(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let ctx = expect_context::<SheetContext>();

    view! {
        <span
            data-slot="sheet-close"
            class=class
            style="display:contents"
            on:click=move |_| ctx.request_close()
        >
            {children()}
        </span>
    }
}
