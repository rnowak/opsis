use leptos::context::Provider;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys;

use super::icons::CheckIcon;
use super::icons::ChevronRightIcon;
#[cfg(feature = "hydrate")]
use crate::hooks::use_floating::{
    FloatingAlign, FloatingOptions, FloatingSide, compute_floating_position,
};
#[cfg(feature = "hydrate")]
use crate::hooks::{use_escape_dismiss, use_focus_restore};

// -- Context --------------------------------------------------------------

/// Selector for navigable menu items (excludes disabled items).
#[cfg(feature = "hydrate")]
const MENU_ITEM_SELECTOR: &str = "[role='menuitem']:not([data-disabled]), \
     [role='menuitemcheckbox']:not([data-disabled]), \
     [role='menuitemradio']:not([data-disabled])";

/// Enabled items that belong directly to `menu` (not to a nested submenu).
#[cfg(feature = "hydrate")]
fn own_menu_items(menu: &web_sys::Element) -> Vec<web_sys::HtmlElement> {
    let Ok(nodes) = menu.query_selector_all(MENU_ITEM_SELECTOR) else {
        return Vec::new();
    };
    (0..nodes.length())
        .filter_map(|i| nodes.item(i))
        .filter_map(|n| n.dyn_into::<web_sys::HtmlElement>().ok())
        .filter(|el| {
            el.closest("[role='menu']")
                .ok()
                .flatten()
                .is_some_and(|m| m == *menu)
        })
        .collect()
}

#[cfg(feature = "hydrate")]
fn is_editable(el: &web_sys::Element) -> bool {
    matches!(el.tag_name().as_str(), "INPUT" | "TEXTAREA" | "SELECT")
        || el
            .dyn_ref::<web_sys::HtmlElement>()
            .is_some_and(|h| h.is_content_editable())
}

#[derive(Clone, Copy)]
pub struct DropdownMenuContext {
    pub open: RwSignal<bool>,
    pub trigger_ref: NodeRef<leptos::html::Div>,
}

impl DropdownMenuContext {
    pub fn close(&self) {
        self.open.set(false);
    }
}

// -- Alignment enum -------------------------------------------------------

#[derive(Default, Clone, Copy, PartialEq)]
pub enum ContentAlign {
    #[default]
    Start,
    Center,
    End,
}

// -- Side enum ------------------------------------------------------------

/// Which edge of the trigger the dropdown opens from.
///
/// - `Bottom` — below the trigger (default for normal menus).
/// - `Right` — to the right of the trigger (useful for sidebar actions).
/// - `Left` / `Top` — the remaining two directions.
///
/// Also sets `data-side` for directional slide-in animations.
#[derive(Default, Clone, Copy, PartialEq)]
pub enum ContentSide {
    #[default]
    Bottom,
    Right,
    Left,
    Top,
}

impl ContentSide {
    fn as_str(self) -> &'static str {
        match self {
            Self::Bottom => "bottom",
            Self::Right => "right",
            Self::Left => "left",
            Self::Top => "top",
        }
    }
}

// -- Item variant enum ----------------------------------------------------

#[derive(Default, Clone, Copy, PartialEq)]
pub enum DropdownMenuItemVariant {
    #[default]
    Default,
    Destructive,
}

// -- Class strings (CN classes from style-nova.css) -----------------------

// overflow-visible: submenus are absolutely positioned inside the content, so
// the default overflow clipping would hide them.
const DROPDOWN_CONTENT_BASE: &str = "z-50 min-w-[8rem] overflow-visible \
    cn-dropdown-menu-content cn-dropdown-menu-content-logical cn-menu-target \
    data-[state=open]:animate-in data-[state=open]:fade-in-0 data-[state=open]:zoom-in-95 \
    data-[side=bottom]:slide-in-from-top-2 \
    data-[side=left]:slide-in-from-right-2 \
    data-[side=right]:slide-in-from-left-2 \
    data-[side=top]:slide-in-from-bottom-2";

const DROPDOWN_ITEM_BASE: &str = "cn-dropdown-menu-item group/dropdown-menu-item relative flex items-center cursor-default \
    select-none outline-hidden \
    data-[disabled]:pointer-events-none data-[disabled]:opacity-50 \
    [&_svg]:pointer-events-none [&_svg]:shrink-0";

const DROPDOWN_LABEL_BASE: &str = "cn-dropdown-menu-label";

const DROPDOWN_SEPARATOR_BASE: &str = "cn-dropdown-menu-separator";

const DROPDOWN_SHORTCUT_BASE: &str = "cn-dropdown-menu-shortcut";

// -- DropdownMenu (root) --------------------------------------------------

/// Root component that provides open/close state and a positioning anchor.
///
/// Renders a `relative` wrapper div. Place `DropdownMenuTrigger` and
/// `DropdownMenuContent` as children. Escape key closes the menu from
/// any focused descendant. An invisible backdrop catches outside clicks.
///
/// Set `no_anchor=true` when used inside an already-positioned container
/// (e.g. `SidebarMenuItem`). The wrapper renders with `display: contents`
/// so it creates no box — child elements remain direct siblings in the
/// parent's layout (important for Tailwind `peer` selectors).
#[component]
pub fn DropdownMenu(
    #[prop(optional)] no_anchor: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let open = RwSignal::new(false);
    let trigger_ref = NodeRef::<leptos::html::Div>::new();
    let ctx = DropdownMenuContext { open, trigger_ref };

    // Escape dismiss + focus restore via shared hooks
    #[cfg(feature = "hydrate")]
    {
        let open_signal = Signal::derive(move || open.get());
        use_escape_dismiss(open_signal, move || open.set(false));
        use_focus_restore(open_signal);
    }

    let classes = if no_anchor {
        format!("contents {}", class)
    } else {
        format!("relative inline-block {}", class)
    };

    view! {
        <Provider value=ctx>
        <div
            data-slot="dropdown-menu"
            class=classes
        >
            // Invisible backdrop — catches outside clicks when menu is open
            <div
                class=move || if open.get() { "fixed inset-0 z-40" } else { "hidden" }
                on:mousedown=move |_| open.set(false)
            />
            {children()}
        </div>
        </Provider>
    }
}

// -- DropdownMenuTrigger --------------------------------------------------

/// Wraps the trigger element (typically a `<Button>`) and toggles the menu.
///
/// Uses `display: contents` so the trigger button participates directly
/// in the parent's layout (important for ButtonGroup composability).
#[component]
pub fn DropdownMenuTrigger(children: Children) -> impl IntoView {
    let ctx = expect_context::<DropdownMenuContext>();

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
                let _ = child.set_attribute("aria-haspopup", "menu");
            }
        });
    }

    view! {
        <div
            data-slot="dropdown-menu-trigger"
            node_ref=ctx.trigger_ref
            style="display:contents"
            data-state=move || if ctx.open.get() { "open" } else { "closed" }
            on:click=move |_| ctx.open.update(|v| *v = !*v)
        >
            {children()}
        </div>
    }
}

// -- DropdownMenuContent --------------------------------------------------

/// The floating panel that appears when the menu is open.
///
/// ## Positioning
///
/// - `side` — which edge of the trigger to attach to (`Bottom` default,
///   `Right`, `Left`, `Top`). Sets `data-side` for slide-in animations.
/// - `align` — alignment along the chosen edge (`Start`, `Center`, `End`).
///   For `side=Bottom/Top`: horizontal alignment. For `side=Right/Left`: vertical.
///
/// | `side`      | `align=Start`              | `align=Center`                   | `align=End`                 |
/// |-------------|----------------------------|----------------------------------|-----------------------------|
/// | **Bottom**  | below, left-aligned        | below, centered                  | below, right-aligned        |
/// | **Top**     | above, left-aligned        | above, centered                  | above, right-aligned        |
/// | **Right**   | right, top-aligned         | right, vertically centered       | right, bottom-aligned       |
/// | **Left**    | left, top-aligned          | left, vertically centered        | left, bottom-aligned        |
///
/// ## Portal mode
///
/// Set `portal=true` when inside a container with `overflow: hidden/auto`
/// (e.g. sidebars). Uses `position: fixed` calculated from the trigger's
/// bounding rect, escaping any overflow clipping. Handles the CSS spec
/// quirk where `transform` on an ancestor changes the containing block.
#[component]
pub fn DropdownMenuContent(
    #[prop(optional)] align: ContentAlign,
    #[prop(optional)] side: ContentSide,
    #[prop(optional)] portal: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<DropdownMenuContext>();
    let open = ctx.open;
    let side_str = side.as_str();

    let content_ref = NodeRef::<leptos::html::Div>::new();

    // Auto-focus first item when menu opens + keyboard navigation
    #[cfg(feature = "hydrate")]
    {
        use leptos::ev::keydown;

        let typeahead = crate::hooks::TypeaheadState::new();

        Effect::new(move |_| {
            if open.get() {
                request_animation_frame(move || {
                    if let Some(content) = content_ref.try_get_untracked().flatten()
                        && let Some(first) = own_menu_items(&content).into_iter().next()
                    {
                        let _ = first.focus();
                    }
                });
            }
        });

        // Keyboard navigation while open. Only acts when focus is inside this
        // menu, so unrelated inputs and other menus keep their keys.
        crate::hooks::use_window_listener(keydown, move |e: leptos::ev::KeyboardEvent| {
            if !open.try_get_untracked().unwrap_or(false) {
                return;
            }
            if e.ctrl_key() || e.meta_key() || e.alt_key() || e.is_composing() {
                return;
            }
            let Some(root) = content_ref.try_get_untracked().flatten() else {
                return;
            };
            let Some(active) = leptos::prelude::document().active_element() else {
                return;
            };
            if !root.contains(Some(&active)) || is_editable(&active) {
                return;
            }
            let Ok(Some(menu)) = active.closest("[role='menu']") else {
                return;
            };
            let key = e.key();
            match key.as_str() {
                "ArrowDown" | "ArrowUp" | "Home" | "End" => {
                    e.prevent_default();
                    let items = own_menu_items(&menu);
                    let len = items.len();
                    if len == 0 {
                        return;
                    }
                    let current_idx = items.iter().position(|el| {
                        let a: &web_sys::Element = el.as_ref();
                        *a == active
                    });
                    let next_idx = match key.as_str() {
                        "ArrowDown" => current_idx.map_or(0, |i| (i + 1) % len),
                        "ArrowUp" => current_idx.map_or(len - 1, |i| (i + len - 1) % len),
                        "Home" => 0,
                        _ => len - 1,
                    };
                    let h = &items[next_idx];
                    let _ = h.focus();
                    crate::hooks::scroll_into_view_if_needed(h);
                }
                "ArrowRight" => {
                    if active.get_attribute("data-slot").as_deref()
                        == Some("dropdown-menu-sub-trigger")
                    {
                        e.prevent_default();
                        if active.get_attribute("data-state").as_deref() != Some("open")
                            && let Ok(h) = active.clone().dyn_into::<web_sys::HtmlElement>()
                        {
                            h.click();
                        }
                        if let Ok(Some(sub)) = active.closest("[data-slot='dropdown-menu-sub']") {
                            request_animation_frame(move || {
                                if let Ok(Some(sc)) =
                                    sub.query_selector("[data-slot='dropdown-menu-sub-content']")
                                    && let Some(first) = own_menu_items(&sc).into_iter().next()
                                {
                                    let _ = first.focus();
                                }
                            });
                        }
                    }
                }
                "ArrowLeft" => {
                    if menu.get_attribute("data-slot").as_deref()
                        == Some("dropdown-menu-sub-content")
                        && let Ok(Some(sub)) = menu.closest("[data-slot='dropdown-menu-sub']")
                        && let Ok(Some(trigger)) =
                            sub.query_selector("[data-slot='dropdown-menu-sub-trigger']")
                        && let Ok(h) = trigger.dyn_into::<web_sys::HtmlElement>()
                    {
                        e.prevent_default();
                        h.click();
                        let _ = h.focus();
                    }
                }
                "Tab" => {
                    // Close without trapping Tab; focus restore handles the rest.
                    let _ = open.try_set(false);
                }
                "Enter" | " " => {
                    e.prevent_default();
                    if let Ok(h) = active.dyn_into::<web_sys::HtmlElement>() {
                        h.click();
                    }
                }
                _ => {
                    if let Ok(el) = menu.dyn_into::<web_sys::HtmlElement>()
                        && typeahead.handle_key(&key, &el, MENU_ITEM_SELECTOR)
                    {
                        e.prevent_default();
                    }
                }
            }
        });
    }

    if portal {
        #[cfg(feature = "hydrate")]
        let tick = crate::hooks::use_floating_updates(
            open.into(),
            move || {
                ctx.trigger_ref
                    .get_untracked()
                    .and_then(|e| e.first_element_child())
            },
            move || content_ref.get_untracked().map(|e| e.into()),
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
                    ContentSide::Bottom => FloatingSide::Bottom,
                    ContentSide::Top => FloatingSide::Top,
                    ContentSide::Right => FloatingSide::Right,
                    ContentSide::Left => FloatingSide::Left,
                };
                let floating_align = match align {
                    ContentAlign::Start => FloatingAlign::Start,
                    ContentAlign::Center => FloatingAlign::Center,
                    ContentAlign::End => FloatingAlign::End,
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

        let portal_classes = format!("{} {}", DROPDOWN_CONTENT_BASE, class);

        view! {
            <div
                data-slot="dropdown-menu-content"
                node_ref=content_ref
                data-state=move || if open.get() { "open" } else { "closed" }
                data-side=side_str
                class=move || if open.get() { portal_classes.clone() } else { "hidden".to_string() }
                style=style
                role="menu"
                tabindex="-1"
            >
                {children()}
            </div>
        }
        .into_any()
    } else {
        // Default absolute-position mode.
        let position_class = match side {
            ContentSide::Bottom => {
                let a = match align {
                    ContentAlign::Start => "left-0",
                    ContentAlign::Center => "left-1/2 -translate-x-1/2",
                    ContentAlign::End => "right-0",
                };
                format!("top-full mt-1 {a}")
            }
            ContentSide::Top => {
                let a = match align {
                    ContentAlign::Start => "left-0",
                    ContentAlign::Center => "left-1/2 -translate-x-1/2",
                    ContentAlign::End => "right-0",
                };
                format!("bottom-full mb-1 {a}")
            }
            ContentSide::Right => {
                let a = match align {
                    ContentAlign::Start => "top-0",
                    ContentAlign::Center => "top-1/2 -translate-y-1/2",
                    ContentAlign::End => "bottom-0",
                };
                format!("left-full ml-1 {a}")
            }
            ContentSide::Left => {
                let a = match align {
                    ContentAlign::Start => "top-0",
                    ContentAlign::Center => "top-1/2 -translate-y-1/2",
                    ContentAlign::End => "bottom-0",
                };
                format!("right-full mr-1 {a}")
            }
        };

        let base = format!(
            "absolute {} {} {}",
            position_class, DROPDOWN_CONTENT_BASE, class,
        );

        view! {
            <div
                data-slot="dropdown-menu-content"
                node_ref=content_ref
                data-state=move || if open.get() { "open" } else { "closed" }
                data-side=side_str
                class={
                    let c = base;
                    move || if open.get() { c.clone() } else { "hidden".to_string() }
                }
                role="menu"
                tabindex="-1"
            >
                {children()}
            </div>
        }
        .into_any()
    }
}

// -- DropdownMenuGroup ----------------------------------------------------

#[component]
pub fn DropdownMenuGroup(
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let classes = if class.is_empty() {
        String::new()
    } else {
        class
    };

    view! {
        <div data-slot="dropdown-menu-group" role="group" class=classes>
            {children()}
        </div>
    }
}

// -- DropdownMenuItem -----------------------------------------------------

/// A clickable menu item. Closes the menu on click unless disabled or `keep_open` is set.
///
/// Use `variant=DropdownMenuItemVariant::Destructive` for dangerous actions.
/// Use `keep_open=true` for selection-style items (e.g. theme pickers).
#[component]
pub fn DropdownMenuItem(
    #[prop(optional)] variant: DropdownMenuItemVariant,
    #[prop(optional)] disabled: bool,
    #[prop(optional)] keep_open: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<DropdownMenuContext>();

    let variant_str = match variant {
        DropdownMenuItemVariant::Default => "default",
        DropdownMenuItemVariant::Destructive => "destructive",
    };

    let classes = format!("{} {}", DROPDOWN_ITEM_BASE, class);

    view! {
        <div
            data-slot="dropdown-menu-item"
            data-variant=variant_str
            data-disabled=disabled.then_some("")
            class=classes
            role="menuitem"
            tabindex="-1"
            on:pointerenter=move |ev: web_sys::PointerEvent| {
                if let Some(el) = ev.current_target() {
                    let _ = el.unchecked_ref::<web_sys::HtmlElement>().focus();
                }
            }
            on:pointerleave=move |ev: web_sys::PointerEvent| {
                if let Some(el) = ev.current_target() {
                    let _ = el.unchecked_ref::<web_sys::HtmlElement>().blur();
                }
            }
            on:click=move |_| {
                if !disabled && !keep_open {
                    ctx.close();
                }
            }
        >
            {children()}
        </div>
    }
}

// -- DropdownMenuLabel ----------------------------------------------------

#[component]
pub fn DropdownMenuLabel(
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let classes = format!("{} {}", DROPDOWN_LABEL_BASE, class);

    view! {
        <div data-slot="dropdown-menu-label" class=classes>
            {children()}
        </div>
    }
}

// -- DropdownMenuSeparator ------------------------------------------------

#[component]
pub fn DropdownMenuSeparator(#[prop(optional, into)] class: String) -> impl IntoView {
    let classes = format!("{} {}", DROPDOWN_SEPARATOR_BASE, class);

    view! {
        <div data-slot="dropdown-menu-separator" role="separator" class=classes />
    }
}

// -- DropdownMenuShortcut -------------------------------------------------

#[component]
pub fn DropdownMenuShortcut(
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let classes = format!("{} {}", DROPDOWN_SHORTCUT_BASE, class);

    view! {
        <span data-slot="dropdown-menu-shortcut" class=classes>
            {children()}
        </span>
    }
}

// -- DropdownMenuCheckboxItem ---------------------------------------------

const DROPDOWN_CHECKBOX_ITEM_BASE: &str = "cn-dropdown-menu-checkbox-item relative flex cursor-default \
     select-none outline-hidden \
     data-[disabled]:pointer-events-none data-[disabled]:opacity-50 \
     [&_svg]:pointer-events-none [&_svg]:shrink-0";

const DROPDOWN_ITEM_INDICATOR_BASE: &str = "cn-dropdown-menu-item-indicator";

/// A menu item with a checkbox indicator on the right.
#[component]
pub fn DropdownMenuCheckboxItem(
    #[prop(into)] checked: Signal<bool>,
    #[prop(optional, into)] on_checked_change: Option<Callback<bool>>,
    #[prop(optional)] disabled: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let classes = format!("{} {}", DROPDOWN_CHECKBOX_ITEM_BASE, class);

    view! {
        <div
            data-slot="dropdown-menu-checkbox-item"
            role="menuitemcheckbox"
            aria-checked=move || checked.get().to_string()
            data-disabled=disabled.then_some("")
            class=classes
            tabindex="-1"
            on:pointerenter=move |ev: web_sys::PointerEvent| {
                if let Some(el) = ev.current_target() {
                    let _ = el.unchecked_ref::<web_sys::HtmlElement>().focus();
                }
            }
            on:pointerleave=move |ev: web_sys::PointerEvent| {
                if let Some(el) = ev.current_target() {
                    let _ = el.unchecked_ref::<web_sys::HtmlElement>().blur();
                }
            }
            on:click=move |_| {
                if !disabled {
                    let new_val = !checked.get_untracked();
                    if let Some(cb) = &on_checked_change {
                        cb.run(new_val);
                    }
                }
            }
        >
            <span class=DROPDOWN_ITEM_INDICATOR_BASE>
                <Show when=move || checked.get()>
                    <CheckIcon size=16 />
                </Show>
            </span>
            {children()}
        </div>
    }
}

// -- DropdownMenuSub (root) -----------------------------------------------

#[derive(Clone, Copy)]
struct DropdownSubContext {
    open: RwSignal<bool>,
}

/// Root for a nested submenu. Place `DropdownMenuSubTrigger` and
/// `DropdownMenuSubContent` as children.
#[component]
pub fn DropdownMenuSub(children: Children) -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <Provider value=DropdownSubContext { open }>
        <div
            data-slot="dropdown-menu-sub"
            data-state=move || if open.get() { "open" } else { "closed" }
            class="relative"
            on:pointerleave=move |_| open.set(false)
        >
            {children()}
        </div>
        </Provider>
    }
}

// -- DropdownMenuSubTrigger ------------------------------------------------

const DROPDOWN_SUB_TRIGGER_BASE: &str = "cn-dropdown-menu-sub-trigger relative flex cursor-default \
     select-none outline-hidden \
     data-[disabled]:pointer-events-none data-[disabled]:opacity-50 \
     [&_svg]:pointer-events-none [&_svg]:shrink-0";

/// Trigger item that opens the submenu on hover.
#[component]
pub fn DropdownMenuSubTrigger(
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let sub_ctx = expect_context::<DropdownSubContext>();
    let classes = format!("{} {}", DROPDOWN_SUB_TRIGGER_BASE, class);

    view! {
        <div
            data-slot="dropdown-menu-sub-trigger"
            data-state=move || if sub_ctx.open.get() { "open" } else { "closed" }
            class=classes
            role="menuitem"
            tabindex="-1"
            on:pointerenter=move |ev: web_sys::PointerEvent| {
                sub_ctx.open.set(true);
                if let Some(el) = ev.current_target() {
                    let _ = el.unchecked_ref::<web_sys::HtmlElement>().focus();
                }
            }
            on:pointerleave=move |ev: web_sys::PointerEvent| {
                if let Some(el) = ev.current_target() {
                    let _ = el.unchecked_ref::<web_sys::HtmlElement>().blur();
                }
            }
            on:click=move |_| sub_ctx.open.update(|v| *v = !*v)
        >
            {children()}
            <ChevronRightIcon size=16 class="ml-auto".to_string() />
        </div>
    }
}

// -- DropdownMenuSubContent ------------------------------------------------

// No overflow-hidden: it would clip the `before:` hover bridge across the gap.
const DROPDOWN_SUB_CONTENT_BASE: &str =
    "cn-dropdown-menu-sub-content cn-menu-target z-50 min-w-[8rem]";

/// Floating panel for a submenu, positioned to the right of the trigger.
#[component]
pub fn DropdownMenuSubContent(
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let sub_ctx = expect_context::<DropdownSubContext>();
    let open = sub_ctx.open;

    let classes = format!(
        "absolute left-full top-0 ml-1 before:absolute before:inset-y-0 before:-left-2 before:w-2 {} {}",
        DROPDOWN_SUB_CONTENT_BASE, class
    );

    view! {
        <div
            data-slot="dropdown-menu-sub-content"
            data-state=move || if open.get() { "open" } else { "closed" }
            data-side="right"
            class={
                let c = classes;
                move || if open.get() { c.clone() } else { "hidden".to_string() }
            }
            role="menu"
            tabindex="-1"
            on:pointerenter=move |_| open.set(true)
        >
            {children()}
        </div>
    }
}

// -- DropdownMenuRadioGroup ------------------------------------------------

#[derive(Clone)]
struct DropdownRadioGroupContext {
    value: RwSignal<String>,
    on_change: Option<Callback<String>>,
}

/// A group of radio items. Only one can be selected at a time.
#[component]
pub fn DropdownMenuRadioGroup(
    #[prop(into)] value: RwSignal<String>,
    #[prop(optional, into)] on_value_change: Option<Callback<String>>,
    children: Children,
) -> impl IntoView {
    view! {
        <Provider value=DropdownRadioGroupContext {
            value,
            on_change: on_value_change,
        }>
            <div data-slot="dropdown-menu-radio-group" role="group">
                {children()}
            </div>
        </Provider>
    }
}

// -- DropdownMenuRadioItem -------------------------------------------------

const DROPDOWN_RADIO_ITEM_BASE: &str = "cn-dropdown-menu-radio-item relative flex cursor-default \
     select-none outline-hidden \
     data-[disabled]:pointer-events-none data-[disabled]:opacity-50 \
     [&_svg]:pointer-events-none [&_svg]:shrink-0";

/// A radio-style menu item. Shows a dot indicator when selected.
#[component]
pub fn DropdownMenuRadioItem(
    #[prop(into)] value: String,
    #[prop(optional)] disabled: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let radio_ctx = expect_context::<DropdownRadioGroupContext>();
    let val = value.clone();
    let val_click = value.clone();
    let classes = format!("{} {}", DROPDOWN_RADIO_ITEM_BASE, class);

    view! {
        <div
            data-slot="dropdown-menu-radio-item"
            role="menuitemradio"
            aria-checked=move || (radio_ctx.value.get() == val).to_string()
            data-disabled=disabled.then_some("")
            class=classes
            tabindex="-1"
            on:pointerenter=move |ev: web_sys::PointerEvent| {
                if let Some(el) = ev.current_target() {
                    let _ = el.unchecked_ref::<web_sys::HtmlElement>().focus();
                }
            }
            on:pointerleave=move |ev: web_sys::PointerEvent| {
                if let Some(el) = ev.current_target() {
                    let _ = el.unchecked_ref::<web_sys::HtmlElement>().blur();
                }
            }
            on:click={
                let val = val_click.clone();
                move |_| {
                    if !disabled {
                        radio_ctx.value.set(val.clone());
                        if let Some(cb) = &radio_ctx.on_change {
                            cb.run(val.clone());
                        }
                    }
                }
            }
        >
            <span class=DROPDOWN_ITEM_INDICATOR_BASE>
                {
                    let val = value.clone();
                    move || {
                        if radio_ctx.value.get() == val {
                            view! {
                                <svg xmlns="http://www.w3.org/2000/svg" width="8" height="8" viewBox="0 0 8 8" fill="currentColor">
                                    <circle cx="4" cy="4" r="4" />
                                </svg>
                            }.into_any()
                        } else {
                            #[allow(clippy::unit_arg, clippy::unused_unit)]
                            view! {}.into_any()
                        }
                    }
                }
            </span>
            {children()}
        </div>
    }
}
