use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys;
use std::cell::Cell;

use crate::icons::{CheckIcon, ChevronDownIcon};

// ── Context ──────────────────────────────────────────────────────────────

#[derive(Clone, Copy)]
pub struct SelectContext {
    pub open: RwSignal<bool>,
    pub value: RwSignal<String>,
    pub trigger_ref: NodeRef<leptos::html::Button>,
    pub disabled: bool,
    /// (value, display_text) pairs registered by SelectItem components.
    items: RwSignal<Vec<(String, String)>>,
}

// ── Size enum ────────────────────────────────────────────────────────────

#[derive(Default, Clone, Copy, PartialEq)]
pub enum SelectTriggerSize {
    Sm,
    #[default]
    Default,
}

impl SelectTriggerSize {
    fn as_str(self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Default => "default",
        }
    }
}

// ── Class strings (CN + structural inline) ───────────────────────────────

// CN .cn-select-trigger covers: border-input, placeholder text color,
//   dark bg/hover, focus-visible border+ring, aria-invalid ring+border,
//   gap-1.5, rounded-lg, border, bg-transparent, py-2, pr-2, pl-2.5,
//   text-sm, transition-colors, select-none, ring sizes, height by
//   data-size, sm rounded, *:data-[slot=select-value] flex+gap, svg size.
// Inline covers: flex layout, width, alignment, whitespace, shadow,
//   outline, disabled states, svg pointer-events+shrink.

const SELECT_TRIGGER_BASE: &str = "cn-select-trigger \
    flex w-full items-center justify-between whitespace-nowrap shadow-xs \
    outline-none disabled:cursor-not-allowed disabled:opacity-50 \
    [&_svg]:pointer-events-none [&_svg]:shrink-0";

// CN .cn-select-content covers: bg-popover, text-popover-foreground,
//   enter/exit animations (fade, zoom, slide), ring, min-w, rounded-lg,
//   shadow-md, ring-1, duration-100.
// Inline covers: z-index, max-height, overflow.

const SELECT_CONTENT_BASE: &str = "cn-select-content cn-select-content-logical cn-menu-target cn-menu-translucent \
    z-50 max-h-72 overflow-x-hidden overflow-y-auto";

// CN .cn-select-item covers: focus bg+text color, gap-1.5, rounded-md,
//   py-1, pr-8, pl-1.5, text-sm, svg size, span flex+gap.
// Inline covers: position, flex layout, cursor, outline, select-none,
//   disabled states, svg pointer-events+shrink.

const SELECT_ITEM_BASE: &str = "cn-select-item \
    relative flex w-full cursor-default items-center \
    outline-hidden select-none \
    data-[disabled]:pointer-events-none data-[disabled]:opacity-50 \
    [&_svg]:pointer-events-none [&_svg]:shrink-0";

const SELECT_LABEL_BASE: &str = "cn-select-label";

const SELECT_SEPARATOR_BASE: &str = "cn-select-separator pointer-events-none";

const SELECT_GROUP_BASE: &str = "cn-select-group";

// ── Select (root) ────────────────────────────────────────────────────────

/// A styled select/combobox matching shadcn's Select primitive.
///
/// Provides open/close state, value tracking, and a hidden form input.
///
/// ```text
/// <Select value=my_signal name="fruit">
///     <SelectTrigger class="w-45">
///         <SelectValue placeholder="Pick a fruit" />
///     </SelectTrigger>
///     <SelectContent>
///         <SelectItem value="apple" text_value="Apple">"Apple"</SelectItem>
///         <SelectItem value="banana" text_value="Banana">"Banana"</SelectItem>
///     </SelectContent>
/// </Select>
/// ```
#[component]
pub fn Select(
    /// The selected value signal. Drives the selection and is updated
    /// when the user picks an item.
    #[prop(into)]
    value: RwSignal<String>,
    /// Name for the hidden `<input>` emitted for form submission.
    /// Omit if not inside a form.
    #[prop(optional, into)]
    name: String,
    /// Disables the trigger button.
    #[prop(optional)]
    disabled: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let open = RwSignal::new(false);
    let trigger_ref = NodeRef::<leptos::html::Button>::new();
    let items: RwSignal<Vec<(String, String)>> = RwSignal::new(Vec::new());

    let ctx = SelectContext {
        open,
        value,
        trigger_ref,
        disabled,
        items,
    };

    let classes = format!("relative {class}");
    let has_name = !name.is_empty();

    // Provide context on the parent Owner so that synchronous children
    // (SelectTrigger, SelectContent, SelectValue) can find it during the
    // initial component tree construction.
    provide_context(ctx);

    // Evaluate children NOW while the correct context is on the parent Owner.
    // SelectTrigger/SelectContent/SelectValue call expect_context during this
    // call and capture the right ctx.
    let children_view = children();

    // Wrap the rendered tree in a reactive closure. Tachys wraps this in a
    // RenderEffect, which creates a **child Owner**. provide_context inside
    // the closure stores on that child Owner — isolated from sibling Selects.
    // Nested reactive closures (e.g. {move || items.map(SelectItem)}) run
    // inside this RenderEffect's scope and find the context via the Owner
    // parent chain.
    let children_cell: Cell<Option<AnyView>> = Cell::new(Some(children_view));
    let name_inner = name;

    // Never-notified trigger forces tachys to create a RenderEffect (giving
    // us our own child Owner for context isolation) but the closure only
    // runs once — no re-render on open/close.
    let _scope = Trigger::new();

    move || {
        _scope.track();
        provide_context(ctx);

        let cv = children_cell.take();
        view! {
            <div
                data-slot="select"
                class=classes.clone()
                on:keydown=move |e: leptos::ev::KeyboardEvent| {
                    if e.key() == "Escape" {
                        open.set(false);
                    }
                }
            >
                {has_name.then(|| {
                    let n = name_inner.clone();
                    view! {
                        <input type="hidden" name=n value=move || value.get() />
                    }
                })}
                // Invisible backdrop — catches outside clicks when open
                <div
                    class=move || if open.get() { "fixed inset-0 z-40" } else { "hidden" }
                    on:mousedown=move |_| open.set(false)
                />
                {cv}
            </div>
        }
    }
}

// ── SelectTrigger ────────────────────────────────────────────────────────

/// The button that toggles the select dropdown.
///
/// Place `SelectValue` inside as the display label.
/// A chevron-down icon is appended automatically.
#[component]
pub fn SelectTrigger(
    #[prop(optional)] size: SelectTriggerSize,
    /// Marks the trigger as invalid (adds `aria-invalid="true"`).
    #[prop(optional)]
    aria_invalid: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<SelectContext>();
    let classes = format!("{SELECT_TRIGGER_BASE} {class}");

    view! {
        <button
            type="button"
            data-slot="select-trigger"
            data-size=size.as_str()
            data-placeholder=move || {
                ctx.value.with(|v| v.is_empty()).then_some("")
            }
            node_ref=ctx.trigger_ref
            class=classes
            disabled=ctx.disabled
            aria-expanded=move || ctx.open.get().to_string()
            aria-haspopup="listbox"
            aria-invalid=aria_invalid.then_some("true")
            on:click=move |_| {
                if !ctx.disabled {
                    ctx.open.update(|v| *v = !*v);
                }
            }
        >
            {children()}
            <ChevronDownIcon class="cn-select-trigger-icon".to_string() />
        </button>
    }
}

// ── SelectValue ──────────────────────────────────────────────────────────

/// Displays the label of the currently selected item, or a placeholder
/// when nothing is selected.
#[component]
pub fn SelectValue(#[prop(optional, into)] placeholder: String) -> impl IntoView {
    let ctx = expect_context::<SelectContext>();

    let display = move || {
        let v = ctx.value.get();
        if v.is_empty() {
            return None;
        }
        ctx.items.with(|entries| {
            entries
                .iter()
                .find(|(val, _)| *val == v)
                .map(|(_, text)| text.clone())
        })
    };

    view! {
        <span data-slot="select-value" class="cn-select-value">
            {move || display().unwrap_or_else(|| placeholder.clone())}
        </span>
    }
}

// ── SelectContent ────────────────────────────────────────────────────────

/// The floating dropdown panel containing selectable items.
///
/// Uses `position: fixed` calculated from the trigger's bounding rect
/// so the panel escapes any ancestor overflow clipping.
/// Supports keyboard navigation (Arrow keys, Enter, Escape) and typeahead.
#[component]
pub fn SelectContent(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let ctx = expect_context::<SelectContext>();
    let open = ctx.open;
    let content_ref = NodeRef::<leptos::html::Div>::new();

    #[cfg(feature = "hydrate")]
    let typeahead = crate::hooks::TypeaheadState::new();

    let base_classes = format!("{SELECT_CONTENT_BASE} {class}");

    // Compute fixed position style from the trigger's bounding rect.
    // Auto-flips to open above the trigger when there isn't enough room below.
    let style = move || {
        if !open.get() {
            return String::new();
        }
        #[cfg(feature = "hydrate")]
        {
            let Some(btn) = ctx.trigger_ref.get() else {
                return String::new();
            };
            let el: &web_sys::HtmlElement = &btn;
            let result = crate::hooks::compute_floating_position(
                el,
                &crate::hooks::FloatingOptions {
                    side: crate::hooks::FloatingSide::Bottom,
                    align: crate::hooks::FloatingAlign::Start,
                    gap: 4.0,
                    flip_threshold: 120.0,
                    match_width: true,
                    viewport_padding: 8.0,
                },
            );
            result.style
        }
        #[cfg(not(feature = "hydrate"))]
        String::new()
    };

    // Lock body scroll while open (prevents the panel detaching from the trigger).
    // Focus the selected item (or the first item) when the dropdown opens.
    #[cfg(feature = "hydrate")]
    Effect::new(move |_| {
        if open.get() {
            crate::hooks::lock_body_scroll();
        } else {
            crate::hooks::unlock_body_scroll();
        }
    });

    // Restore body scroll on unmount (e.g. navigation while open).
    #[cfg(feature = "hydrate")]
    on_cleanup(move || {
        crate::hooks::unlock_body_scroll();
    });

    Effect::new(move || {
        if !open.get() {
            return;
        }
        #[cfg(feature = "hydrate")]
        {
            let Some(el) = content_ref.get() else { return };
            let el_ref: &web_sys::HtmlElement = &el;
            let el_clone = el_ref.clone();
            let cb = wasm_bindgen::closure::Closure::once_into_js(move || {
                let target = el_clone
                    .query_selector("[data-slot='select-item'][data-selected]")
                    .ok()
                    .flatten()
                    .or_else(|| {
                        el_clone
                            .query_selector("[data-slot='select-item']:not([data-disabled])")
                            .ok()
                            .flatten()
                    });
                if let Some(t) = target {
                    let _ = t.unchecked_ref::<web_sys::HtmlElement>().focus();
                }
            });
            let _ = web_sys::window()
                .unwrap()
                .request_animation_frame(cb.as_ref().unchecked_ref());
        }
    });

    view! {
        <div
            node_ref=content_ref
            data-slot="select-content"
            data-state=move || if open.get() { "open" } else { "closed" }
            data-side="bottom"
            class=move || if open.get() { base_classes.clone() } else { "hidden".to_string() }
            style=style
            role="listbox"
            tabindex="-1"
            on:keydown=move |e: leptos::ev::KeyboardEvent| {
                let key = e.key();
                match key.as_str() {
                    "ArrowDown" => {
                        e.prevent_default();
                        #[cfg(feature = "hydrate")]
                        focus_adjacent_item(&e, true);
                    }
                    "ArrowUp" => {
                        e.prevent_default();
                        #[cfg(feature = "hydrate")]
                        focus_adjacent_item(&e, false);
                    }
                    "Enter" | " " => {
                        e.prevent_default();
                        #[cfg(feature = "hydrate")]
                        {
                            if let Some(active) = web_sys::window()
                                .and_then(|w| w.document())
                                .and_then(|d| d.active_element())
                                && active
                                    .matches("[data-slot='select-item']")
                                    .unwrap_or(false)
                                {
                                    active
                                        .unchecked_ref::<web_sys::HtmlElement>()
                                        .click();
                                }
                        }
                    }
                    "Escape" => {
                        ctx.open.set(false);
                        #[cfg(feature = "hydrate")]
                        if let Some(btn) = ctx.trigger_ref.get() {
                            let el: &web_sys::HtmlElement = &btn;
                            let _ = el.focus();
                        }
                    }
                    _ => {
                        #[cfg(feature = "hydrate")]
                        if let Some(el) = content_ref.get() {
                            let container: &web_sys::HtmlElement = &el;
                            typeahead.handle_key(
                                &key,
                                container,
                                "[data-slot='select-item']:not([data-disabled])",
                            );
                        }
                    }
                }
            }
        >
            {children()}
        </div>
    }
}

/// Move focus to the next or previous selectable item within the content.
#[cfg(feature = "hydrate")]
fn focus_adjacent_item(e: &leptos::ev::KeyboardEvent, forward: bool) {
    let Some(current) = e.current_target() else {
        return;
    };
    let container = current.unchecked_ref::<web_sys::HtmlElement>();
    let Ok(nodes) = container.query_selector_all("[data-slot='select-item']:not([data-disabled])")
    else {
        return;
    };
    let len = nodes.length();
    if len == 0 {
        return;
    }

    let active = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.active_element());

    let mut current_idx: Option<u32> = None;
    if let Some(ref active_el) = active {
        for i in 0..len {
            if let Some(node) = nodes.item(i)
                && node == **active_el
            {
                current_idx = Some(i);
                break;
            }
        }
    }

    let next_idx = match current_idx {
        Some(i) => {
            if forward {
                if i + 1 < len { i + 1 } else { 0 }
            } else {
                if i > 0 { i - 1 } else { len - 1 }
            }
        }
        None => {
            if forward {
                0
            } else {
                len - 1
            }
        }
    };

    if let Some(node) = nodes.item(next_idx) {
        let _ = node.unchecked_ref::<web_sys::HtmlElement>().focus();
        crate::hooks::scroll_into_view_if_needed(node.unchecked_ref::<web_sys::HtmlElement>());
    }
}

// ── SelectGroup ──────────────────────────────────────────────────────────

/// Groups related items with optional padding/spacing from CN styles.
#[component]
pub fn SelectGroup(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{SELECT_GROUP_BASE} {class}");
    view! {
        <div data-slot="select-group" role="group" class=classes>
            {children()}
        </div>
    }
}

// ── SelectLabel ──────────────────────────────────────────────────────────

/// A non-interactive label within a SelectGroup.
#[component]
pub fn SelectLabel(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{SELECT_LABEL_BASE} {class}");
    view! {
        <div data-slot="select-label" class=classes>
            {children()}
        </div>
    }
}

// ── SelectItem ───────────────────────────────────────────────────────────

/// A selectable option within the dropdown.
///
/// When clicked, sets the select's value and closes the dropdown.
/// A check indicator appears next to the currently selected item.
#[component]
pub fn SelectItem(
    /// The value submitted when this item is selected.
    #[prop(into)]
    value: String,
    /// Display text shown in the trigger when this item is selected.
    /// Defaults to `value` if omitted.
    #[prop(optional, into)]
    text_value: String,
    #[prop(optional)] disabled: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<SelectContext>();
    let display = if text_value.is_empty() {
        value.clone()
    } else {
        text_value
    };

    // Register (value, display_text) for SelectValue lookup.
    let reg_value = value.clone();
    let reg_display = display.clone();
    ctx.items.update(|entries| {
        if !entries.iter().any(|(v, _)| *v == reg_value) {
            entries.push((reg_value, reg_display));
        }
    });

    let classes = format!("{SELECT_ITEM_BASE} {class}");

    // Clones for closures that need the value.
    let v_selected = value.clone();
    let v_aria = value.clone();
    let v_check = value.clone();
    let v_click = value.clone();

    view! {
        <div
            data-slot="select-item"
            data-disabled=disabled.then_some("")
            data-selected=move || ctx.value.with(|v| *v == v_selected).then_some("")
            class=classes
            role="option"
            tabindex="-1"
            aria-selected=move || ctx.value.with(|v| *v == v_aria).to_string()
            on:pointerenter=move |ev: web_sys::PointerEvent| {
                if !disabled
                    && let Some(el) = ev.current_target() {
                        let _ = el.unchecked_ref::<web_sys::HtmlElement>().focus();
                    }
            }
            on:pointerleave=move |ev: web_sys::PointerEvent| {
                if let Some(el) = ev.current_target() {
                    let _ = el.unchecked_ref::<web_sys::HtmlElement>().blur();
                }
            }
            on:click={
                let v = v_click;
                move |_| {
                    if !disabled {
                        ctx.value.set(v.clone());
                        ctx.open.set(false);
                        #[cfg(feature = "hydrate")]
                        if let Some(btn) = ctx.trigger_ref.get() {
                            let el: &web_sys::HtmlElement = &btn;
                            let _ = el.focus();
                        }
                    }
                }
            }
        >
            <span data-slot="select-item-indicator" class="cn-select-item-indicator">
                <Show when={
                    let v = v_check;
                    move || ctx.value.with(|current| *current == v)
                }>
                    <CheckIcon size=16 />
                </Show>
            </span>
            <span data-slot="select-item-text" class="cn-select-item-text">
                {children()}
            </span>
        </div>
    }
}

// ── SelectSeparator ──────────────────────────────────────────────────────

/// A visual separator between items or groups.
#[component]
pub fn SelectSeparator(#[prop(optional, into)] class: String) -> impl IntoView {
    let classes = format!("{SELECT_SEPARATOR_BASE} {class}");
    view! {
        <div data-slot="select-separator" role="separator" class=classes />
    }
}
