use leptos::prelude::*;

// -- Class strings --------------------------------------------------------
// CN class (`cn-radio-group`) owns: grid, gap.
// Inline Tailwind owns: nothing extra needed.

const RADIO_GROUP_BASE: &str = "cn-radio-group";

// CN class (`cn-radio-group-item`) owns: size, rounded-full, border, colors,
// data-checked states, focus-visible ring, aria-invalid ring/border.
// Inline Tailwind owns: shrink, shadow, transition, outline, disabled states.

const RADIO_GROUP_ITEM_BASE: &str = "cn-radio-group-item group/radio-group-item peer opsis-radio-group-item \
    shrink-0 shadow-xs transition-[color,box-shadow] outline-none \
    disabled:cursor-not-allowed disabled:opacity-50";

// Upstream uses inline classes for the indicator, not CN classes.
// CN's cn-radio-group-indicator has `size-4` which overflows the bordered
// button and shifts the dot off-center. We use flexbox centering instead.
const RADIO_GROUP_INDICATOR_BASE: &str = "flex items-center justify-center size-full";

// Dot: a small filled circle centered by the parent flexbox.
const RADIO_GROUP_INDICATOR_ICON_BASE: &str = "size-2 rounded-full bg-primary";

/// Selector for enabled radio items within a group.
#[cfg(feature = "hydrate")]
const RADIO_ITEM_SELECTOR: &str = "button[role='radio']:not([disabled])";

// -- Context --------------------------------------------------------------

#[derive(Clone, Copy)]
struct RadioGroupContext {
    value: RwSignal<String>,
    /// NodeRef for the container div to scope keyboard navigation.
    #[allow(dead_code)]
    container_ref: NodeRef<leptos::html::Div>,
}

// -- Components -----------------------------------------------------------

/// A set of radio buttons where only one can be selected at a time.
///
/// Manages a shared `value` signal. Each `RadioGroupItem` child checks
/// its own value against the group's.
///
/// For form submission, pass `name` — a hidden `<input>` is rendered
/// with the current value.
#[component]
pub fn RadioGroup(
    /// Controlled value — the currently selected item's value string.
    #[prop(optional, into)]
    value: Option<RwSignal<String>>,
    /// Default value for uncontrolled mode.
    #[prop(optional, into)]
    default_value: String,
    /// Hidden input `name` for form submission.
    #[prop(optional, into)]
    name: String,
    /// Disables all items in the group.
    #[prop(optional, into)]
    disabled: MaybeProp<bool>,
    /// Callback when the selected value changes.
    #[prop(optional, into)]
    on_value_change: Option<Callback<String>>,
    /// Extra CSS classes.
    #[prop(optional, into)]
    class: String,
    children: Children,
) -> impl IntoView {
    let current = value.unwrap_or_else(|| RwSignal::new(default_value));
    let has_name = !name.is_empty();
    let container_ref: NodeRef<leptos::html::Div> = NodeRef::new();

    // Provide context so RadioGroupItem can read/write the value.
    provide_context(RadioGroupContext {
        value: current,
        container_ref,
    });
    // Also provide disabled state so items inherit it.
    provide_context(RadioGroupDisabled(disabled));
    // Provide the callback so items can notify.
    provide_context(RadioGroupOnChange(on_value_change));

    // Keyboard navigation: Arrow keys move selection among items.
    #[cfg(feature = "hydrate")]
    {
        use leptos::ev::keydown;
        use wasm_bindgen::JsCast;

        let _ =
            leptos::prelude::window_event_listener(keydown, move |ev: web_sys::KeyboardEvent| {
                let key = ev.key();
                let is_arrow = matches!(
                    key.as_str(),
                    "ArrowDown" | "ArrowUp" | "ArrowLeft" | "ArrowRight" | "Home" | "End"
                );
                if !is_arrow {
                    return;
                }

                // Only handle if focus is inside our container.
                let Some(container_el) = container_ref.get() else {
                    return;
                };
                let container: &web_sys::HtmlElement = &container_el;
                let doc = leptos::prelude::document();
                let Some(active) = doc.active_element() else {
                    return;
                };
                if !container.contains(Some(&active)) {
                    return;
                }

                ev.prevent_default();

                // Get all enabled radio items.
                let Ok(items) = container.query_selector_all(RADIO_ITEM_SELECTOR) else {
                    return;
                };

                let count = items.length() as usize;
                if count == 0 {
                    return;
                }

                // Find currently focused index.
                let mut current_idx: Option<usize> = None;
                for i in 0..count {
                    if let Some(node) = items.get(i as u32)
                        && let Some(el) = node.dyn_ref::<web_sys::Element>()
                        && *el == active
                    {
                        current_idx = Some(i);
                        break;
                    }
                }

                let idx = current_idx.unwrap_or(0);
                let next_idx = match key.as_str() {
                    "ArrowDown" | "ArrowRight" => (idx + 1) % count,
                    "ArrowUp" | "ArrowLeft" => (idx + count - 1) % count,
                    "Home" => 0,
                    "End" => count - 1,
                    _ => return,
                };

                // Focus the next item and select it.
                if let Some(node) = items.get(next_idx as u32)
                    && let Some(el) = node.dyn_ref::<web_sys::HtmlElement>()
                {
                    el.focus().ok();
                    crate::hooks::scroll_into_view_if_needed(el);
                    // Get the item's value from data-value attribute.
                    if let Some(val) = el.get_attribute("data-value") {
                        let _ = current.try_set(val.clone());
                        if let Some(cb) = on_value_change.as_ref() {
                            cb.run(val);
                        }
                    }
                }
            });
    }

    let classes = format!("{RADIO_GROUP_BASE} {class}");

    view! {
        <div
            role="radiogroup"
            data-slot="radio-group"
            node_ref=container_ref
            class=classes
        >
            {children()}
        </div>
        {move || {
            if has_name {
                Some(view! {
                    <input
                        type="hidden"
                        name=name.clone()
                        value=move || current.get()
                    />
                })
            } else {
                None
            }
        }}
    }
}

#[derive(Clone, Copy)]
struct RadioGroupDisabled(MaybeProp<bool>);

#[derive(Clone)]
struct RadioGroupOnChange(Option<Callback<String>>);

/// A single radio item within a `RadioGroup`.
///
/// Renders as a `<button role="radio">` with a filled circle indicator
/// when selected. Uses roving tabindex — only the selected item (or first
/// if none selected) is tabbable.
#[component]
pub fn RadioGroupItem(
    /// The value this item represents. When selected, the group's value
    /// is set to this string.
    #[prop(into)]
    value: String,
    /// Disables this individual item (overrides group disabled).
    #[prop(optional, into)]
    disabled: MaybeProp<bool>,
    /// Mark as invalid for validation styling.
    #[prop(optional)]
    aria_invalid: bool,
    /// Extra CSS classes.
    #[prop(optional, into)]
    class: String,
) -> impl IntoView {
    let ctx = expect_context::<RadioGroupContext>();
    let group_disabled = expect_context::<RadioGroupDisabled>().0;
    let on_change = expect_context::<RadioGroupOnChange>().0;

    let item_value = value.clone();
    let item_value_click = value.clone();
    let item_value_tabindex = value.clone();

    let is_checked = Memo::new(move |_| ctx.value.get() == item_value);
    let is_disabled = Signal::derive(move || {
        disabled.get().unwrap_or(false) || group_disabled.get().unwrap_or(false)
    });

    // Roving tabindex: only the checked item (or first item if none checked)
    // gets tabindex="0". Others get tabindex="-1".
    let tabindex = Memo::new(move |_| {
        let current_val = ctx.value.get();
        let my_val = item_value_tabindex.clone();
        if current_val == my_val { "0" } else { "-1" }
    });

    let classes = format!("{RADIO_GROUP_ITEM_BASE} {class}");

    view! {
        <button
            type="button"
            role="radio"
            data-slot="radio-group-item"
            data-value=value
            aria-checked=move || if is_checked.get() { "true" } else { "false" }
            aria-invalid=aria_invalid.then_some("true")
            data-state=move || if is_checked.get() { "checked" } else { "unchecked" }
            data-checked=move || is_checked.get().then_some("")
            disabled=move || is_disabled.get()
            tabindex=move || tabindex.get()
            class=classes
            on:click=move |ev: leptos::ev::MouseEvent| {
                ev.stop_propagation();
                if is_disabled.get() {
                    return;
                }
                ctx.value.set(item_value_click.clone());
                if let Some(cb) = &on_change {
                    cb.run(ctx.value.get_untracked());
                }
            }
        >
            <span data-slot="radio-group-indicator" class=RADIO_GROUP_INDICATOR_BASE>
                <Show when=move || is_checked.get()>
                    <span data-slot="radio-group-indicator-icon" class=RADIO_GROUP_INDICATOR_ICON_BASE />
                </Show>
            </span>
        </button>
    }
}
