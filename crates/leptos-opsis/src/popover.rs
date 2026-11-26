#[cfg(feature = "hydrate")]
use crate::hooks::use_floating::{
    FloatingAlign, FloatingOptions, FloatingSide, compute_floating_position,
};
#[cfg(feature = "hydrate")]
use crate::hooks::{use_auto_focus, use_focus_restore};
use leptos::context::Provider;
use leptos::prelude::*;
#[cfg(feature = "hydrate")]
use leptos::wasm_bindgen::JsCast;
#[cfg(feature = "hydrate")]
use leptos::web_sys;

// -- Alignment enum -------------------------------------------------------

#[derive(Default, Clone, Copy, PartialEq)]
pub enum PopoverAlign {
    #[default]
    Center,
    Start,
    End,
}

// -- Side enum ------------------------------------------------------------

#[derive(Default, Clone, Copy, PartialEq)]
pub enum PopoverSide {
    #[default]
    Bottom,
    Top,
    Right,
    Left,
}

impl PopoverSide {
    fn as_str(self) -> &'static str {
        match self {
            Self::Bottom => "bottom",
            Self::Top => "top",
            Self::Right => "right",
            Self::Left => "left",
        }
    }
}

// -- Context --------------------------------------------------------------

#[derive(Clone, Copy)]
pub struct PopoverContext {
    pub open: RwSignal<bool>,
    pub trigger_ref: NodeRef<leptos::html::Div>,
    pub content_ref: NodeRef<leptos::html::Div>,
}

// -- Class strings --------------------------------------------------------

const POPOVER_CONTENT_BASE: &str =
    "cn-popover-content cn-popover-content-logical z-50 w-72 outline-hidden";

// -- Popover (root) -------------------------------------------------------

/// Root component for a click-triggered floating popover.
///
/// Provides open/close state to children. Place `PopoverTrigger` and
/// `PopoverContent` as children.
#[component]
pub fn Popover(
    #[prop(optional)] open: Option<RwSignal<bool>>,
    children: Children,
) -> impl IntoView {
    let open = open.unwrap_or_else(|| RwSignal::new(false));
    let trigger_ref = NodeRef::<leptos::html::Div>::new();
    let content_ref = NodeRef::<leptos::html::Div>::new();
    let ctx = PopoverContext {
        open,
        trigger_ref,
        content_ref,
    };

    // Focus management: auto-focus first focusable on open, restore on close.
    #[cfg(feature = "hydrate")]
    {
        let active = Signal::derive(move || open.get());
        use_auto_focus(content_ref, active);
        use_focus_restore(active);
        crate::hooks::use_escape_dismiss(active, move || open.set(false));
    }

    view! {
        <Provider value=ctx>
        <div
            data-slot="popover"
            class="relative"
        >
            // Invisible backdrop — catches outside clicks when popover is open
            <div
                class=move || if open.get() { "fixed inset-0 z-40" } else { "hidden" }
                on:mousedown=move |_| open.set(false)
            />
            {children()}
        </div>
        </Provider>
    }
}

// -- PopoverTrigger -------------------------------------------------------

/// Wraps the trigger element and toggles the popover on click.
#[component]
pub fn PopoverTrigger(children: Children) -> impl IntoView {
    let ctx = expect_context::<PopoverContext>();

    // Apply aria-expanded/aria-haspopup to the first child element (the actual
    // button) instead of the wrapper <div>, since ARIA attributes like
    // aria-expanded are not allowed on elements with implicit role="generic".
    #[cfg(feature = "hydrate")]
    {
        let trigger_ref = ctx.trigger_ref;
        Effect::new(move |_| {
            let open = ctx.open.get();
            if let Some(el) = trigger_ref.get()
                && let Some(child) = el.first_element_child()
            {
                let _ = child.set_attribute("aria-expanded", &open.to_string());
                let _ = child.set_attribute("aria-haspopup", "dialog");
            }
        });
    }

    view! {
        <div
            data-slot="popover-trigger"
            node_ref=ctx.trigger_ref
            style="display:contents"
            on:click=move |_| ctx.open.update(|v| *v = !*v)
        >
            {children()}
        </div>
    }
}

// -- PopoverContent -------------------------------------------------------

/// Floating panel that appears when the popover is open.
///
/// Uses `position: fixed` with containing-block awareness (same as
/// `DropdownMenuContent` portal mode and `TooltipContent`).
#[component]
pub fn PopoverContent(
    #[prop(optional)] align: PopoverAlign,
    #[prop(optional)] side: PopoverSide,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<PopoverContext>();
    let open = ctx.open;
    let side_str = side.as_str();
    let _ = (&align, &side); // used inside #[cfg(feature = "hydrate")]

    #[cfg(feature = "hydrate")]
    let tick = crate::hooks::use_floating_updates(
        open.into(),
        move || {
            ctx.trigger_ref
                .get_untracked()
                .and_then(|e| e.first_element_child())
        },
        move || ctx.content_ref.get_untracked().map(|e| e.into()),
    );
    let style = move || {
        if !open.get() {
            return String::new();
        }
        #[cfg(feature = "hydrate")]
        {
            tick.track();
            let Some(el) = ctx.trigger_ref.get() else {
                return String::new();
            };
            let el_ref: &web_sys::HtmlElement = &el;
            let Some(child) = el_ref.first_element_child() else {
                return String::new();
            };
            let child_el = child.unchecked_ref::<web_sys::HtmlElement>();

            let floating_side = match side {
                PopoverSide::Bottom => FloatingSide::Bottom,
                PopoverSide::Top => FloatingSide::Top,
                PopoverSide::Right => FloatingSide::Right,
                PopoverSide::Left => FloatingSide::Left,
            };
            let floating_align = match align {
                PopoverAlign::Start => FloatingAlign::Start,
                PopoverAlign::Center => FloatingAlign::Center,
                PopoverAlign::End => FloatingAlign::End,
            };

            let result = compute_floating_position(
                child_el,
                &FloatingOptions {
                    side: floating_side,
                    align: floating_align,
                    gap: 4.0,
                    flip_threshold: 120.0,
                    match_width: false,
                    viewport_padding: 8.0,
                },
            );
            result.style
        }
        #[cfg(not(feature = "hydrate"))]
        String::new()
    };

    let content_classes = format!("{} {}", POPOVER_CONTENT_BASE, class);

    view! {
        <div
            data-slot="popover-content"
            node_ref=ctx.content_ref
            data-state=move || if open.get() { "open" } else { "closed" }
            data-side=side_str
            class=move || if open.get() { content_classes.clone() } else { "hidden".to_string() }
            style=style
            role="dialog"
            tabindex="-1"
        >
            {children()}
        </div>
    }
}
