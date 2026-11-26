use leptos::prelude::*;
#[cfg(feature = "hydrate")]
use leptos::wasm_bindgen::JsCast;
use std::cell::Cell;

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

/// Unique counter for generating tooltip instance IDs.
static TOOLTIP_INSTANCE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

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
    let instance_id = TOOLTIP_INSTANCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let content_id = format!("tooltip-{instance_id}");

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

    // Provide on parent Owner so synchronous children find it.
    provide_context(ctx);
    // Evaluate children NOW while context is available.
    let children_view = children();

    // Wrap in a reactive closure → tachys creates a RenderEffect with its
    // own child Owner, isolating provide_context from sibling Tooltips.
    let children_cell: Cell<Option<AnyView>> = Cell::new(Some(children_view));
    let _scope = Trigger::new();

    move || {
        _scope.track();
        provide_context(ctx);
        children_cell.take()
    }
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
        let content_id = ctx.content_id.get_value();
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
            let _ = child.set_attribute("aria-describedby", &content_id);

            // Suppression flag — after pointerdown, ignore open triggers
            // until the pointer leaves AND re-enters. Cleared on mouseenter
            // (not mouseleave) because mouseleave fires spuriously when a
            // dialog overlay appears over the trigger.
            let suppressed = Rc::new(Cell::new(false));

            let enter_suppressed = suppressed.clone();
            let enter_open = open;
            let enter_cb = wasm_bindgen::closure::Closure::<dyn Fn()>::wrap(Box::new(move || {
                enter_suppressed.set(false);
                enter_open.set(true);
            }));
            let _ = child
                .add_event_listener_with_callback("mouseenter", enter_cb.as_ref().unchecked_ref());
            enter_cb.forget();

            let leave_open = open;
            let leave_cb = wasm_bindgen::closure::Closure::<dyn Fn()>::wrap(Box::new(move || {
                leave_open.set(false);
            }));
            let _ = child
                .add_event_listener_with_callback("mouseleave", leave_cb.as_ref().unchecked_ref());
            leave_cb.forget();

            // Dismiss on click and suppress until pointer leaves.
            let click_suppressed = suppressed.clone();
            let click_open = open;
            let click_cb = wasm_bindgen::closure::Closure::<dyn Fn()>::wrap(Box::new(move || {
                click_suppressed.set(true);
                click_open.set(false);
            }));
            let _ = child
                .add_event_listener_with_callback("pointerdown", click_cb.as_ref().unchecked_ref());
            click_cb.forget();

            let focus_suppressed = suppressed.clone();
            let focus_open = open;
            let focus_cb = wasm_bindgen::closure::Closure::<dyn Fn()>::wrap(Box::new(move || {
                if !focus_suppressed.get() {
                    focus_open.set(true);
                }
            }));
            let _ = child
                .add_event_listener_with_callback("focusin", focus_cb.as_ref().unchecked_ref());
            focus_cb.forget();

            let blur_open = open;
            let blur_cb = wasm_bindgen::closure::Closure::<dyn Fn()>::wrap(Box::new(move || {
                blur_open.set(false);
            }));
            let _ = child
                .add_event_listener_with_callback("focusout", blur_cb.as_ref().unchecked_ref());
            blur_cb.forget();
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

    let style = move || {
        if !open.get() {
            return String::new();
        }
        #[cfg(feature = "hydrate")]
        {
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

    view! {
        <div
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
