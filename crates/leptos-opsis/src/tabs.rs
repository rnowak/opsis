use leptos::context::Provider;
use leptos::prelude::*;
#[cfg(feature = "hydrate")]
use leptos::wasm_bindgen::JsCast;

// ---------------------------------------------------------------------------
// Context
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct TabsContext {
    value: RwSignal<String>,
    orientation: TabsOrientation,
    uid: StoredValue<String>,
}

// ---------------------------------------------------------------------------
// Orientation enum
// ---------------------------------------------------------------------------

#[derive(Default, Clone, Copy, PartialEq)]
pub enum TabsOrientation {
    #[default]
    Horizontal,
    Vertical,
}

impl TabsOrientation {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }
}

// ---------------------------------------------------------------------------
// TabsList variant enum
// ---------------------------------------------------------------------------

#[derive(Default, Clone, Copy, PartialEq)]
pub enum TabsListVariant {
    #[default]
    Default,
    Line,
}

impl TabsListVariant {
    pub fn classes(&self) -> &'static str {
        match self {
            Self::Default => "bg-muted",
            Self::Line => "gap-1 bg-transparent",
        }
    }

    fn as_str(&self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Line => "line",
        }
    }
}

// ---------------------------------------------------------------------------
// Class strings
// ---------------------------------------------------------------------------

// Tabs root
// CN `.cn-tabs` owns: gap-2
// Inline: group container, flex layout, orientation-dependent direction
const TABS_BASE: &str = "cn-tabs group/tabs flex data-horizontal:flex-col";

// TabsList
// CN `.cn-tabs-list` owns: rounded-lg, p-[3px], group-data-horizontal/tabs:h-8,
//   data-[variant=line]:rounded-none
// Inline: flex container, sizing, text color, vertical orientation adjustments
const TABS_LIST_BASE: &str = "cn-tabs-list group/tabs-list inline-flex w-fit \
    items-center justify-center text-muted-foreground \
    group-data-vertical/tabs:h-fit group-data-vertical/tabs:flex-col";

// TabsTrigger
// CN `.cn-tabs-trigger` owns: gap-1.5, rounded-md, border, border-transparent,
//   px-1.5, py-0.5, text-sm, font-medium, variant-gated shadow states, svg sizing
// Inline: layout, states, appearance/interaction not in CN
const TABS_TRIGGER_BASE: &str = "cn-tabs-trigger relative inline-flex \
    h-[calc(100%-1px)] flex-1 items-center justify-center whitespace-nowrap \
    text-foreground/60 transition-all \
    group-data-vertical/tabs:w-full group-data-vertical/tabs:justify-start \
    hover:text-foreground \
    focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 \
    focus-visible:outline-1 focus-visible:outline-ring \
    disabled:pointer-events-none disabled:opacity-50 \
    dark:text-muted-foreground dark:hover:text-foreground \
    [&_svg]:pointer-events-none [&_svg]:shrink-0 \
    group-data-[variant=line]/tabs-list:bg-transparent \
    group-data-[variant=line]/tabs-list:data-active:bg-transparent \
    dark:group-data-[variant=line]/tabs-list:data-active:border-transparent \
    dark:group-data-[variant=line]/tabs-list:data-active:bg-transparent \
    data-active:bg-background data-active:text-foreground \
    dark:data-active:border-input dark:data-active:bg-input/30 \
    dark:data-active:text-foreground \
    after:absolute after:bg-foreground after:opacity-0 after:transition-opacity \
    group-data-horizontal/tabs:after:inset-x-0 \
    group-data-horizontal/tabs:after:bottom-[-5px] \
    group-data-horizontal/tabs:after:h-0.5 \
    group-data-vertical/tabs:after:inset-y-0 \
    group-data-vertical/tabs:after:-right-1 \
    group-data-vertical/tabs:after:w-0.5 \
    group-data-[variant=line]/tabs-list:data-active:after:opacity-100";

// TabsContent
// CN `.cn-tabs-content` owns: text-sm
// Inline: flex-1, outline-none
const TABS_CONTENT_BASE: &str = "cn-tabs-content flex-1 outline-none";

// ---------------------------------------------------------------------------
// Tabs (root)
// ---------------------------------------------------------------------------

/// Root wrapper for a tab set. Provides active-tab state to children.
///
/// ```text
/// <Tabs default_value="account">
///     <TabsList>
///         <TabsTrigger value="account">"Account"</TabsTrigger>
///         <TabsTrigger value="password">"Password"</TabsTrigger>
///     </TabsList>
///     <TabsContent value="account">"Account content"</TabsContent>
///     <TabsContent value="password">"Password content"</TabsContent>
/// </Tabs>
/// ```
#[component]
pub fn Tabs(
    /// The value of the tab that should be active initially.
    #[prop(into)]
    default_value: String,
    /// Controlled value. When provided, overrides internal state.
    #[prop(optional, into)]
    value: Option<RwSignal<String>>,
    /// Orientation of the tab set.
    #[prop(optional)]
    orientation: TabsOrientation,
    /// Extra CSS classes.
    #[prop(optional, into)]
    class: String,
    children: Children,
) -> impl IntoView {
    let active = value.unwrap_or_else(|| RwSignal::new(default_value));
    let ctx = TabsContext {
        value: active,
        orientation,
        uid: StoredValue::new(crate::hooks::use_id("tabs", None)),
    };

    let classes = format!("{TABS_BASE} {class}");

    view! {
        <Provider value=ctx>
            <div
                data-slot="tabs"
                data-orientation=orientation.as_str()
                class=classes
            >
                {children()}
            </div>
        </Provider>
    }
}

// ---------------------------------------------------------------------------
// TabsList
// ---------------------------------------------------------------------------

/// Container for `TabsTrigger` buttons.
#[component]
pub fn TabsList(
    /// Visual variant.
    #[prop(optional)]
    variant: TabsListVariant,
    /// Extra CSS classes.
    #[prop(optional, into)]
    class: String,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<TabsContext>();
    let classes = format!("{TABS_LIST_BASE} {} {class}", variant.classes());

    view! {
        <div
            data-slot="tabs-list"
            data-variant=variant.as_str()
            role="tablist"
            aria-orientation=ctx.orientation.as_str()
            class=classes
            on:keydown=move |e: leptos::ev::KeyboardEvent| {
                let key = e.key();
                let (prev, next) = match ctx.orientation {
                    TabsOrientation::Horizontal => ("ArrowLeft", "ArrowRight"),
                    TabsOrientation::Vertical => ("ArrowUp", "ArrowDown"),
                };
                let dir = match key.as_str() {
                    k if k == next => Some(true),
                    k if k == prev => Some(false),
                    "Home" => {
                        e.prevent_default();
                        #[cfg(feature = "hydrate")]
                        focus_tab_at_edge(&e, true);
                        None
                    }
                    "End" => {
                        e.prevent_default();
                        #[cfg(feature = "hydrate")]
                        focus_tab_at_edge(&e, false);
                        None
                    }
                    _ => None,
                };
                if let Some(_forward) = dir {
                    e.prevent_default();
                    #[cfg(feature = "hydrate")]
                    focus_adjacent_tab(&e, _forward);
                }
            }
        >
            {children()}
        </div>
    }
}

// ---------------------------------------------------------------------------
// TabsTrigger
// ---------------------------------------------------------------------------

/// A single tab button. Must be placed inside a `TabsList`.
#[component]
pub fn TabsTrigger(
    /// The value this trigger activates.
    #[prop(into)]
    value: String,
    /// Disables the trigger.
    #[prop(optional)]
    disabled: bool,
    /// Extra CSS classes.
    #[prop(optional, into)]
    class: String,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<TabsContext>();
    let val_click = value.clone();
    let val_id = value.clone();

    let is_active = {
        let val = value.clone();
        Memo::new(move |_| ctx.value.get() == val)
    };
    let classes = format!("{TABS_TRIGGER_BASE} {class}");

    view! {
        <button
            data-slot="tabs-trigger"
            type="button"
            role="tab"
            id=format!("{}-tab-{val_id}", ctx.uid.get_value())
            aria-selected=move || if is_active.get() { "true" } else { "false" }
            aria-controls=format!("{}-panel-{}", ctx.uid.get_value(), value)
            data-state=move || if is_active.get() { "active" } else { "inactive" }
            tabindex=move || if is_active.get() { "0" } else { "-1" }
            disabled=disabled
            class=classes
            on:click=move |_| {
                if !disabled {
                    ctx.value.set(val_click.clone());
                }
            }
        >
            {children()}
        </button>
    }
}

// ---------------------------------------------------------------------------
// TabsContent
// ---------------------------------------------------------------------------

/// Content panel for a tab. Visible when its `value` matches the active tab.
#[component]
pub fn TabsContent(
    /// The tab value this content is associated with.
    #[prop(into)]
    value: String,
    /// Extra CSS classes.
    #[prop(optional, into)]
    class: String,
    children: ChildrenFn,
) -> impl IntoView {
    let ctx = expect_context::<TabsContext>();
    let is_active = {
        let val = value.clone();
        Memo::new(move |_| ctx.value.get() == val)
    };
    let classes = format!("{TABS_CONTENT_BASE} {class}");

    view! {
        // The panel shell stays in the DOM so `aria-controls` always resolves;
        // only its children are mounted while active.
        <div
            data-slot="tabs-content"
            role="tabpanel"
            id=format!("{}-panel-{value}", ctx.uid.get_value())
            aria-labelledby=format!("{}-tab-{value}", ctx.uid.get_value())
            tabindex=move || is_active.get().then_some("0")
            hidden=move || !is_active.get()
            data-state=move || if is_active.get() { "active" } else { "inactive" }
            class=classes
        >
            <Show when=move || is_active.get()>{children()}</Show>
        </div>
    }
}

// ---------------------------------------------------------------------------
// Keyboard navigation helpers
// ---------------------------------------------------------------------------

/// Focus the next or previous non-disabled tab trigger.
#[cfg(feature = "hydrate")]
fn focus_adjacent_tab(e: &leptos::ev::KeyboardEvent, forward: bool) {
    let Some(current_target) = e.current_target() else {
        return;
    };
    let container = current_target.unchecked_ref::<web_sys::HtmlElement>();
    let Ok(nodes) = container.query_selector_all("[data-slot='tabs-trigger']:not([disabled])")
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
            } else if i > 0 {
                i - 1
            } else {
                len - 1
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
        let el = node.unchecked_ref::<web_sys::HtmlElement>();
        let _ = el.focus();
    }
}

/// Focus the first or last non-disabled tab trigger.
#[cfg(feature = "hydrate")]
fn focus_tab_at_edge(e: &leptos::ev::KeyboardEvent, first: bool) {
    let Some(current_target) = e.current_target() else {
        return;
    };
    let container = current_target.unchecked_ref::<web_sys::HtmlElement>();
    let Ok(nodes) = container.query_selector_all("[data-slot='tabs-trigger']:not([disabled])")
    else {
        return;
    };
    let len = nodes.length();
    if len == 0 {
        return;
    }

    let idx = if first { 0 } else { len - 1 };
    if let Some(node) = nodes.item(idx) {
        let el = node.unchecked_ref::<web_sys::HtmlElement>();
        let _ = el.focus();
    }
}
