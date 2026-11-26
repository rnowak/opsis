use leptos::context::Provider;
use leptos::prelude::*;
#[cfg(feature = "hydrate")]
use leptos::wasm_bindgen::JsCast;

#[cfg(feature = "hydrate")]
use crate::hooks::use_escape_dismiss;
#[cfg(feature = "hydrate")]
use crate::hooks::use_floating::{
    FloatingAlign, FloatingOptions, FloatingSide, compute_floating_position,
};

// -- Side enum ------------------------------------------------------------

#[derive(Default, Clone, Copy, PartialEq)]
pub enum TooltipSide {
    #[default]
    Bottom,
    Top,
    Right,
    Left,
}

impl TooltipSide {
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
struct TooltipContext {
    open: RwSignal<bool>,
    trigger_ref: NodeRef<leptos::html::Div>,
    /// Unique ID for the tooltip content (for aria-describedby).
    content_id: StoredValue<String>,
}

// -- Class strings --------------------------------------------------------

const TOOLTIP_CONTENT_BASE: &str = "cn-tooltip-content cn-tooltip-content-logical z-50 w-fit text-balance bg-foreground text-background";

// -- TooltipProvider ------------------------------------------------------

/// Wraps a subtree to enable Tooltip components.
/// Currently a passthrough; included for API parity with shadcn.
#[component]
pub fn TooltipProvider(children: Children) -> impl IntoView {
    children()
}

// -- Tooltip (root) -------------------------------------------------------

/// Root wrapper for a tooltip. Provides open/close state context.
///
/// Uses the reactive-closure-wrapper pattern to isolate context from
/// sibling `<Tooltip>` instances (see `#[component]` Owner scope docs).
///
/// ```text
/// <Tooltip>
///     <TooltipTrigger>
///         <Button>"Hover me"</Button>
///     </TooltipTrigger>
///     <TooltipContent side=TooltipSide::Right>
///         "Tooltip text"
///     </TooltipContent>
/// </Tooltip>
/// ```
#[component]
pub fn Tooltip(children: Children) -> impl IntoView {
    let content_id = crate::hooks::use_id("tooltip", None);

    let open = RwSignal::new(false);
    let trigger_ref = NodeRef::new();
    let ctx = TooltipContext {
        open,
        trigger_ref,
        content_id: StoredValue::new(content_id),
    };

    // Escape dismiss
    #[cfg(feature = "hydrate")]
    {
        let open_signal = Signal::derive(move || open.get());
        use_escape_dismiss(open_signal, move || open.set(false));
    }

    view! { <Provider value=ctx>{children()}</Provider> }
}

// -- TooltipTrigger -------------------------------------------------------

/// Wraps the element that activates the tooltip on hover/focus.
///
/// Uses `display: contents` to avoid interfering with parent layout.
/// Event listeners are attached to the first child element on the client.
#[component]
pub fn TooltipTrigger(children: Children) -> impl IntoView {
    let ctx = expect_context::<TooltipContext>();

    #[cfg(feature = "hydrate")]
    {
        use leptos::prelude::Effect;
        use std::cell::Cell;
        use std::rc::Rc;
        let trigger_ref = ctx.trigger_ref;
        let open = ctx.open;
        let content_id = ctx.content_id;
        Effect::new(move |_| {
            let Some(el) = trigger_ref.get() else {
                return;
            };
            let el_ref: &web_sys::HtmlElement = &el;
            let Some(child) = el_ref.first_element_child() else {
                return;
            };
            let child = child.unchecked_ref::<web_sys::HtmlElement>().clone();

            // Set aria-describedby pointing to the tooltip content
            let _ = child.set_attribute("aria-describedby", &content_id.get_value());

            // Suppression flag — after pointerdown, ignore open triggers
            // until the pointer leaves AND re-enters. Cleared on mouseenter
            // (not mouseleave) because mouseleave fires spuriously when a
            // dialog overlay appears over the trigger.
            let suppressed = Rc::new(Cell::new(false));
            let target: web_sys::EventTarget = child.into();
            // Signals live in the tooltip's owner; use checked writes since
            // listeners can fire during teardown.
            let listen = |name: &'static str, f: Box<dyn Fn()>| {
                crate::hooks::use_event_listener(target.clone(), name, false, move |_| f());
            };

            let s = suppressed.clone();
            listen(
                "mouseenter",
                Box::new(move || {
                    s.set(false);
                    let _ = open.try_set(true);
                }),
            );
            listen(
                "mouseleave",
                Box::new(move || {
                    let _ = open.try_set(false);
                }),
            );
            // Dismiss on click and suppress until pointer leaves.
            let s = suppressed.clone();
            listen(
                "pointerdown",
                Box::new(move || {
                    s.set(true);
                    let _ = open.try_set(false);
                }),
            );
            let s = suppressed.clone();
            listen(
                "focusin",
                Box::new(move || {
                    if !s.get() {
                        let _ = open.try_set(true);
                    }
                }),
            );
            listen(
                "focusout",
                Box::new(move || {
                    let _ = open.try_set(false);
                }),
            );
        });
    }

    view! {
        <div
            data-slot="tooltip-trigger"
            node_ref=ctx.trigger_ref
            style="display:contents"
        >
            {children()}
        </div>
    }
}

// -- TooltipContent -------------------------------------------------------

/// Floating tooltip panel positioned relative to the trigger.
///
/// Uses `position: fixed` with containing-block awareness (handles
/// ancestors with CSS transforms that change the fixed-positioning
/// reference frame).
#[component]
pub fn TooltipContent(
    #[prop(optional)] side: TooltipSide,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<TooltipContext>();
    let open = ctx.open;
    let side_str = side.as_str();

    #[cfg(feature = "hydrate")]
    let tick = crate::hooks::use_floating_updates(
        open.into(),
        move || {
            ctx.trigger_ref
                .get_untracked()
                .and_then(|e| e.first_element_child())
        },
        || None,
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
                TooltipSide::Bottom => FloatingSide::Bottom,
                TooltipSide::Top => FloatingSide::Top,
                TooltipSide::Right => FloatingSide::Right,
                TooltipSide::Left => FloatingSide::Left,
            };

            let result = compute_floating_position(
                child_el,
                &FloatingOptions {
                    side: floating_side,
                    align: FloatingAlign::Center,
                    gap: 4.0,
                    flip_threshold: 40.0,
                    match_width: false,
                    viewport_padding: 8.0,
                },
            );
            result.style
        }
        #[cfg(not(feature = "hydrate"))]
        String::new()
    };

    let classes = format!("{} {}", TOOLTIP_CONTENT_BASE, class);
    let content_id = ctx.content_id.get_value();
    let content_ref = NodeRef::<leptos::html::Div>::new();

    // Server and client IDs differ; adopt the rendered one so the trigger's
    // aria-describedby points at this element after hydration.
    #[cfg(feature = "hydrate")]
    Effect::new(move |_| {
        let Some(el) = content_ref.get() else {
            return;
        };
        let id = crate::hooks::adopt_rendered_id(&el, "id", ctx.content_id);
        if let Some(child) = ctx
            .trigger_ref
            .get_untracked()
            .and_then(|t| t.first_element_child())
        {
            let _ = child.set_attribute("aria-describedby", &id);
        }
    });

    view! {
        <div
            node_ref=content_ref
            data-slot="tooltip-content"
            id=content_id
            data-state=move || if open.get() { "open" } else { "closed" }
            data-side=side_str
            role="tooltip"
            class=move || if open.get() { classes.clone() } else { "hidden".to_string() }
            style=style
        >
            {children()}
        </div>
    }
}
