use leptos::context::Provider;
use leptos::prelude::*;

use crate::hooks::use_persisted::use_persisted_bool;

// -- Context --------------------------------------------------------------

#[derive(Clone, Copy)]
struct CollapsibleContext {
    open: RwSignal<bool>,
    content_id: StoredValue<String>,
}

// -- Collapsible (root) ---------------------------------------------------

/// A collapsible container with open/closed state.
///
/// Sets `data-state="open"/"closed"` on the root element, enabling Tailwind
/// group selectors for child animations:
///
/// ```text
/// <Collapsible default_open=true class="group/collapsible">
///     <CollapsibleTrigger class="cursor-pointer flex items-center">
///         "Title"
///         <ChevronRightIcon class="ml-auto transition-transform
///             group-data-[state=open]/collapsible:rotate-90" />
///     </CollapsibleTrigger>
///     <CollapsibleContent>
///         "Hidden content"
///     </CollapsibleContent>
/// </Collapsible>
/// ```
/// When `storage_key` is set, the server and the first client render both use
/// `default_open`, so hydration never mismatches. The stored value is applied
/// right after hydration (`CollapsibleRestoreScript` can pre-correct the DOM
/// before first paint). Transitions are suppressed on `CollapsibleContent`
/// until after that first frame.
#[component]
pub fn Collapsible(
    #[prop(optional)] default_open: bool,
    /// When set, the open/closed state is persisted to `localStorage`
    /// under this key and restored on mount.
    #[prop(optional)]
    storage_key: Option<&'static str>,
    /// Render as `<li>` instead of `<div>`. Use when the Collapsible is a
    /// direct child of a `<ul>` (e.g. `SidebarMenu` or `SidebarMenuSub`)
    /// to preserve valid list structure for accessibility.
    #[prop(optional)]
    as_li: bool,
    /// Extra `data-slot` value to set on the root element (e.g. "sidebar-menu-item").
    #[prop(optional)]
    data_slot_extra: Option<&'static str>,
    /// Extra `data-sidebar` value to set on the root element (e.g. "menu-item").
    #[prop(optional)]
    data_sidebar: Option<&'static str>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let open = match storage_key {
        // Persisted: server and first client render both use `default_open`;
        // the stored value is applied right after hydration.
        Some(key) => use_persisted_bool(key, default_open),
        None => RwSignal::new(default_open),
    };
    let persist_key = storage_key.unwrap_or_default();
    let state = move || if open.get() { "open" } else { "closed" };

    let ctx = CollapsibleContext {
        open,
        content_id: StoredValue::new(crate::hooks::use_id("collapsible", None)),
    };

    if as_li {
        view! {
            <Provider value=ctx>
            <li
                data-slot=data_slot_extra.unwrap_or("collapsible")
                data-collapsible=""
                data-sidebar=data_sidebar
                data-persist-key=persist_key
                data-state=state
                class=class
            >
                {children()}
            </li>
            </Provider>
        }
        .into_any()
    } else {
        view! {
            <Provider value=ctx>
            <div
                data-slot="collapsible"
                data-sidebar=data_sidebar
                data-persist-key=persist_key
                data-state=state
                class=class
            >
                {children()}
            </div>
            </Provider>
        }
        .into_any()
    }
}

// -- CollapsibleTrigger ---------------------------------------------------

/// Element that toggles the parent `Collapsible`'s open state.
///
/// Defaults to rendering with `role="button"` and `tabindex="0"` for
/// keyboard accessibility when wrapping non-interactive content (e.g. text).
/// Set `as_button=false` when the trigger wraps an already-interactive child
/// (e.g. `SidebarMenuButton`) to avoid nested-interactive violations.
#[component]
pub fn CollapsibleTrigger(
    /// When false, omit `role="button"` and `tabindex` on the wrapper to
    /// avoid nested-interactive issues when the child is already a button.
    #[prop(optional, default = true)]
    as_button: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<CollapsibleContext>();

    let role = as_button.then_some("button");
    let tabindex = as_button.then_some("0");

    view! {
        <div
            data-slot="collapsible-trigger"
            role=role
            tabindex=tabindex
            aria-expanded=move || as_button.then(|| ctx.open.get().to_string())
            aria-controls=move || as_button.then(|| ctx.content_id.get_value())
            class=class
            on:click=move |_| ctx.open.update(|v| *v = !*v)
            on:keydown=move |e: leptos::ev::KeyboardEvent| {
                // Only handle keys pressed on the wrapper itself; an interactive
                // child already turns Enter/Space into a click.
                if !as_button {
                    return;
                }
                let on_self = e.target() == e.current_target();
                if on_self && (e.key() == "Enter" || e.key() == " ") {
                    e.prevent_default();
                    ctx.open.update(|v| *v = !*v);
                }
            }
        >
            {children()}
        </div>
    }
}

// -- CollapsibleContent ---------------------------------------------------

/// Content area that animates open/closed via a CSS grid height transition.
///
/// Transitions are suppressed until after the first frame to avoid a visible
/// snap when hydration corrects the state from a persisted `storage_key`.
#[component]
pub fn CollapsibleContent(
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<CollapsibleContext>();

    // Start without transitions so hydration corrections are instant.
    let ready = RwSignal::new(false);
    #[cfg(feature = "hydrate")]
    {
        // Enable transitions after one frame (hydration correction is done).
        // One-shot frame callback; `try_set` tolerates owner disposal.
        Effect::new(move |_| {
            request_animation_frame(move || {
                let _ = ready.try_set(true);
            });
        });
    }

    let base_class = format!("grid {}", class);

    view! {
        <div
            data-slot="collapsible-content"
            id=ctx.content_id.get_value()
            inert=move || (!ctx.open.get()).then_some("")
            data-state=move || if ctx.open.get() { "open" } else { "closed" }
            class=move || {
                let open_class = if ctx.open.get() { "grid-rows-[1fr]" } else { "grid-rows-[0fr]" };
                if ready.get() {
                    format!("{base_class} {open_class} transition-[grid-template-rows] duration-200 ease-in-out")
                } else {
                    format!("{base_class} {open_class}")
                }
            }
        >
            <div class="overflow-hidden">
                {children()}
            </div>
        </div>
    }
}
