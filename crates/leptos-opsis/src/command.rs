use leptos::context::Provider;
use leptos::prelude::*;
#[cfg(feature = "hydrate")]
use leptos::wasm_bindgen::JsCast;

// -- Context --------------------------------------------------------------

/// Selector for visible command items (excludes hidden/filtered ones).
#[cfg(feature = "hydrate")]
const COMMAND_ITEM_SELECTOR: &str = "[data-slot='command-item']:not(.hidden)";

#[derive(Clone, Copy)]
pub struct CommandContext {
    pub search: RwSignal<String>,
    /// Number of CommandItems currently visible (matching the search).
    pub visible_count: RwSignal<usize>,
    /// ID of the currently keyboard-selected item (for aria-activedescendant).
    pub selected_id: RwSignal<String>,
    /// Counter for generating unique item IDs.
    item_counter: RwSignal<u32>,
    /// Unique ID prefix for this Command instance.
    id_prefix: StoredValue<String>,
}

impl CommandContext {
    /// Generate the next unique item ID.
    pub fn next_item_id(&self) -> String {
        let n = self.item_counter.get_untracked();
        self.item_counter.set(n + 1);
        let prefix = self.id_prefix.get_value();
        format!("{prefix}-item-{n}")
    }
}

// -- Class strings --------------------------------------------------------

const COMMAND_BASE: &str = "cn-command";
const COMMAND_INPUT_WRAPPER_BASE: &str = "cn-command-input-wrapper";
const COMMAND_INPUT_BASE: &str = "cn-command-input";
const COMMAND_LIST_BASE: &str = "cn-command-list";
const COMMAND_EMPTY_BASE: &str = "cn-command-empty";
const COMMAND_GROUP_BASE: &str = "cn-command-group";
const COMMAND_SEPARATOR_BASE: &str = "cn-command-separator";
const COMMAND_ITEM_BASE: &str = "cn-command-item group/command-item";

// -- Command (root) -------------------------------------------------------

/// Root component for a searchable command list.
///
/// Provides a search context. Place `CommandInput`, `CommandList`, etc.
/// as children.
#[component]
pub fn Command(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let instance_id = crate::hooks::use_id("cmd", None);
    let id_prefix = instance_id.clone();

    let search = RwSignal::new(String::new());
    let visible_count = RwSignal::new(0usize);
    let selected_id = RwSignal::new(String::new());
    let ctx = CommandContext {
        search,
        visible_count,
        selected_id,
        item_counter: RwSignal::new(0),
        id_prefix: StoredValue::new(id_prefix.clone()),
    };
    let root_ref = NodeRef::<leptos::html::Div>::new();

    // Reset selection when search changes (filtered items may disappear)
    Effect::new(move |_| {
        let _ = search.get();
        selected_id.set(String::new());
    });

    // Keyboard navigation: ArrowDown/Up/Enter/Home/End
    #[cfg(feature = "hydrate")]
    {
        use leptos::ev::keydown;

        crate::hooks::use_window_listener(keydown, move |e: leptos::ev::KeyboardEvent| {
            // Only handle events when focus is inside this Command instance
            let doc = document();
            let Some(active) = doc.active_element() else {
                return;
            };
            let Some(root) = root_ref.try_get_untracked().flatten() else {
                return;
            };
            let root_el: &web_sys::HtmlElement = &root;
            if !root_el.contains(Some(&active)) {
                return;
            }

            let key = e.key();
            match key.as_str() {
                "ArrowDown" | "ArrowUp" | "Home" | "End" => {
                    e.prevent_default();

                    let Ok(items) = root_el.query_selector_all(COMMAND_ITEM_SELECTOR) else {
                        return;
                    };
                    let len = items.length();
                    if len == 0 {
                        let _ = selected_id.try_set(String::new());
                        return;
                    }

                    let current_sel = selected_id.try_get_untracked().unwrap_or_default();
                    let current_idx = if current_sel.is_empty() {
                        None
                    } else {
                        (0..len).find(|&i| {
                            items
                                .item(i)
                                .and_then(|node| {
                                    node.dyn_ref::<web_sys::Element>()
                                        .and_then(|el| el.get_attribute("id"))
                                })
                                .as_deref()
                                == Some(&current_sel)
                        })
                    };

                    let next_idx = match key.as_str() {
                        "ArrowDown" => match current_idx {
                            Some(i) => (i + 1) % len,
                            None => 0,
                        },
                        "ArrowUp" => match current_idx {
                            Some(i) => {
                                if i == 0 {
                                    len - 1
                                } else {
                                    i - 1
                                }
                            }
                            None => len - 1,
                        },
                        "Home" => 0,
                        "End" => len - 1,
                        _ => return,
                    };

                    if let Some(el) = items.item(next_idx)
                        && let Some(html_el) = el.dyn_ref::<web_sys::HtmlElement>()
                        && let Some(id) = html_el.get_attribute("id")
                    {
                        let _ = selected_id.try_set(id);
                        // Scroll into view
                        let opts = web_sys::ScrollIntoViewOptions::new();
                        opts.set_block(web_sys::ScrollLogicalPosition::Nearest);
                        html_el.scroll_into_view_with_scroll_into_view_options(&opts);
                    }
                }
                "Enter" => {
                    let sel = selected_id.try_get_untracked().unwrap_or_default();
                    if !sel.is_empty() {
                        e.prevent_default();
                        let selector = format!("[id='{}']", sel.replace('\'', ""));
                        if let Ok(Some(el)) = root_el.query_selector(&selector) {
                            el.unchecked_ref::<web_sys::HtmlElement>().click();
                        }
                    }
                }
                _ => {}
            }
        });
    }

    let classes = format!("{} {}", COMMAND_BASE, class);

    view! {
        <Provider value=ctx>
            <div data-slot="command" node_ref=root_ref data-cmd-id=instance_id.clone() class=classes>
                {children()}
            </div>
        </Provider>
    }
}

// -- CommandInput ---------------------------------------------------------

/// Search input for the command list. Automatically filters `CommandItem`
/// children that don't match the search query.
///
/// Implements the WAI-ARIA combobox pattern: maintains focus while
/// `aria-activedescendant` tracks the keyboard-selected item.
#[component]
pub fn CommandInput(
    #[prop(optional, into)] placeholder: String,
    #[prop(optional, into)] aria_label: Option<String>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let ctx = expect_context::<CommandContext>();
    let classes = format!("{} {}", COMMAND_INPUT_BASE, class);
    let listbox_id = {
        let prefix = ctx.id_prefix.get_value();
        // prefix is "cmd-N", listbox ID is "cmd-N-listbox"
        format!("{prefix}-listbox")
    };

    let active_descendant = move || {
        let id = ctx.selected_id.get();
        if id.is_empty() { None } else { Some(id) }
    };

    view! {
        <div data-slot="command-input-wrapper" class=COMMAND_INPUT_WRAPPER_BASE>
            <div class="flex items-center gap-2 px-2">
                <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="cn-command-input-icon">
                    <path d="m21 21-4.34-4.34" />
                    <circle cx="11" cy="11" r="8" />
                </svg>
                <input
                    data-slot="command-input"
                    type="text"
                    role="combobox"
                    aria-expanded="true"
                    aria-autocomplete="list"
                    aria-controls=listbox_id
                    aria-activedescendant=active_descendant
                    class=classes
                    placeholder=placeholder
                    aria-label=aria_label
                    prop:value=move || ctx.search.try_get().unwrap_or_default()
                    on:input:target=move |ev| {
                        ctx.search.try_set(ev.target().value());
                    }
                />
            </div>
        </div>
    }
}

// -- CommandList -----------------------------------------------------------

/// Scrollable container for command items and groups.
#[component]
pub fn CommandList(
    #[prop(optional, into)] aria_label: Option<String>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<CommandContext>();
    let classes = format!("{} {}", COMMAND_LIST_BASE, class);
    let listbox_id = {
        let prefix = ctx.id_prefix.get_value();
        format!("{prefix}-listbox")
    };

    view! {
        <div data-slot="command-list" id=listbox_id role="listbox" aria-label=aria_label class=classes>
            {children()}
        </div>
    }
}

// -- CommandEmpty ---------------------------------------------------------

/// Shown when no items match the search. Only visible when no `CommandItem`
/// children are visible.
#[component]
pub fn CommandEmpty(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let ctx = expect_context::<CommandContext>();
    let classes = format!("{} {}", COMMAND_EMPTY_BASE, class);
    let content = children();

    view! {
        <div
            data-slot="command-empty"
            class=classes
            style:display=move || if ctx.visible_count.try_get().unwrap_or(0) == 0 { "" } else { "none" }
        >
            {content}
        </div>
    }
}

// -- CommandGroup ---------------------------------------------------------

/// Groups command items with an optional heading.
#[component]
pub fn CommandGroup(
    #[prop(optional, into)] heading: String,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let classes = format!("{} {}", COMMAND_GROUP_BASE, class);

    view! {
        <div data-slot="command-group" role="group" class=classes>
            {(!heading.is_empty()).then(|| view! {
                <div cmdk-group-heading="">{heading}</div>
            })}
            {children()}
        </div>
    }
}

// -- CommandSeparator -----------------------------------------------------

#[component]
pub fn CommandSeparator(#[prop(optional, into)] class: String) -> impl IntoView {
    let classes = format!("{} {}", COMMAND_SEPARATOR_BASE, class);

    view! {
        <div data-slot="command-separator" role="none" class=classes />
    }
}

// -- CommandItem ----------------------------------------------------------

/// A selectable item in the command list.
///
/// If `keywords` or the child text content matches the search query,
/// the item is visible; otherwise it's hidden.
///
/// Use `value` for matching against the search (case-insensitive substring match).
/// Without a `value`, the item's rendered text is matched instead.
#[component]
pub fn CommandItem(
    /// Value used for search filtering. If empty, the item's text content is
    /// searched instead (client-side, at filter time).
    #[prop(optional, into)]
    value: String,
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] on_select: Option<Callback<()>>,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<CommandContext>();
    let val = value.to_lowercase();
    let classes = format!("{} {}", COMMAND_ITEM_BASE, class);
    let item_id = StoredValue::new(ctx.next_item_id());
    let rendered_id = item_id.get_value();
    let item_ref = NodeRef::<leptos::html::Div>::new();

    // Server and client IDs differ; adopt the rendered one so selection
    // matches the IDs keyboard navigation reads from the DOM.
    #[cfg(feature = "hydrate")]
    Effect::new(move |_| {
        if let Some(el) = item_ref.get() {
            crate::hooks::adopt_rendered_id(&el, "id", item_id);
        }
    });

    let visible = Memo::new(move |_| {
        let q = ctx.search.get().to_lowercase();
        if q.is_empty() {
            return true;
        }
        if !val.is_empty() {
            return val.contains(&q);
        }
        #[cfg(feature = "hydrate")]
        if let Some(el) = item_ref.get_untracked() {
            return el
                .text_content()
                .unwrap_or_default()
                .to_lowercase()
                .contains(&q);
        }
        true
    });

    // Track visibility in the shared counter.
    Effect::new(move |prev: Option<bool>| {
        let Some(is_visible) = visible.try_get() else {
            return prev.unwrap_or(false);
        };
        match prev {
            None => {
                // First run — register if visible.
                if is_visible {
                    ctx.visible_count.try_update(|c| *c += 1);
                }
            }
            Some(was_visible) => {
                if was_visible && !is_visible {
                    ctx.visible_count.try_update(|c| *c = c.saturating_sub(1));
                } else if !was_visible && is_visible {
                    ctx.visible_count.try_update(|c| *c += 1);
                }
            }
        }
        is_visible
    });

    // Decrement on cleanup (component disposed).
    on_cleanup(move || {
        if visible.try_get_untracked().unwrap_or(false) {
            ctx.visible_count.try_update(|c| *c = c.saturating_sub(1));
        }
    });

    let is_selected = Memo::new(move |_| {
        let selected = ctx.selected_id.get();
        item_id
            .try_with_value(|id| *id == selected)
            .unwrap_or(false)
    });

    view! {
        <div
            data-slot="command-item"
            node_ref=item_ref
            id=rendered_id
            data-value=value
            data-selected=move || if is_selected.get() { "true" } else { "false" }
            aria-selected=move || if is_selected.get() { "true" } else { "false" }
            role="option"
            class=move || if visible.try_get().unwrap_or(false) { classes.clone() } else { "hidden".to_string() }
            tabindex="-1"
            on:click=move |_| {
                if let Some(cb) = &on_select {
                    cb.run(());
                }
            }
            on:pointerenter=move |_| {
                ctx.selected_id.set(item_id.get_value());
            }
            on:pointerleave=move |_| {
                ctx.selected_id.set(String::new());
            }
        >
            {children()}
        </div>
    }
}
