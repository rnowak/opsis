use leptos::prelude::*;

use super::{
    SidebarContext, SidebarMenuButtonSize, SidebarMenuButtonVariant, SidebarMenuSubButtonSize,
};
use crate::tooltip::{Tooltip, TooltipContent, TooltipSide, TooltipTrigger};

// ── Class Consts ──────────────────────────────────────────────────────────

const SIDEBAR_MENU_BASE: &str = "cn-sidebar-menu flex w-full min-w-0 flex-col";

const SIDEBAR_MENU_ITEM_BASE: &str = "group/menu-item relative";

const SIDEBAR_MENU_BUTTON_BASE: &str = "cn-sidebar-menu-button peer/menu-button flex w-full items-center \
     overflow-hidden text-left outline-hidden \
     disabled:pointer-events-none disabled:opacity-50 \
     aria-disabled:pointer-events-none aria-disabled:opacity-50 \
     [&>span:last-child]:truncate [&>svg]:size-4 [&>svg]:shrink-0";

const SIDEBAR_MENU_ACTION_BASE: &str = "cn-sidebar-menu-action flex items-center justify-center \
     outline-hidden transition-transform \
     after:absolute after:-inset-2 md:after:hidden \
     group-data-[collapsible=icon]:hidden";

const SIDEBAR_MENU_BADGE_BASE: &str = "cn-sidebar-menu-badge tabular-nums select-none";

const SIDEBAR_MENU_SKELETON_BASE: &str = "cn-sidebar-menu-skeleton flex items-center";

const SIDEBAR_MENU_SUB_BASE: &str = "cn-sidebar-menu-sub flex min-w-0 flex-col";

const SIDEBAR_MENU_SUB_ITEM_BASE: &str = "group/menu-sub-item relative";

const SIDEBAR_MENU_SUB_BUTTON_BASE: &str = "cn-sidebar-menu-sub-button flex min-w-0 -translate-x-px items-center \
     overflow-hidden outline-hidden \
     disabled:pointer-events-none disabled:opacity-50 \
     aria-disabled:pointer-events-none aria-disabled:opacity-50 \
     [&>span:last-child]:truncate [&>svg]:shrink-0 \
     group-data-[collapsible=icon]:hidden";

// ── SidebarMenu ───────────────────────────────────────────────────────────

/// `<ul>` container for a list of `SidebarMenuItem` components.
#[component]
pub fn SidebarMenu(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", SIDEBAR_MENU_BASE, class);

    view! {
        <ul data-slot="sidebar-menu" data-sidebar="menu" class=classes>
            {children()}
        </ul>
    }
}

// ── SidebarMenuItem ───────────────────────────────────────────────────────

/// `<li>` wrapper for menu buttons and actions.
#[component]
pub fn SidebarMenuItem(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", SIDEBAR_MENU_ITEM_BASE, class);

    view! {
        <li data-slot="sidebar-menu-item" data-sidebar="menu-item" class=classes>
            {children()}
        </li>
    }
}

// ── SidebarMenuButton ─────────────────────────────────────────────────────

/// The primary interactive element within a `SidebarMenuItem`.
///
/// - `is_active` marks the current page / selected item.
/// - `tooltip` text is shown when the sidebar is collapsed to icons (desktop).
/// - Use `href` to render an `<a>` tag instead of a `<button>`.
#[component]
pub fn SidebarMenuButton(
    #[prop(optional)] variant: SidebarMenuButtonVariant,
    #[prop(optional)] size: SidebarMenuButtonSize,
    #[prop(optional, into)] is_active: MaybeProp<bool>,
    /// Tooltip text shown when the sidebar is collapsed to icons.
    #[prop(optional, into)]
    tooltip: Option<String>,
    #[prop(optional, into)] href: Option<String>,
    #[prop(optional, into)] class: String,
    children: ChildrenFn,
) -> impl IntoView {
    let classes = format!(
        "{} {} {} {}",
        SIDEBAR_MENU_BUTTON_BASE,
        variant.classes(),
        size.classes(),
        class
    );
    let size_str = size.as_str();

    let button = if let Some(url) = href {
        view! {
            <a
                data-slot="sidebar-menu-button"
                data-sidebar="menu-button"
                data-size=size_str
                data-active=move || is_active.get().unwrap_or(false).then_some("true")
                aria-current=move || is_active.get().unwrap_or(false).then_some("page")
                class=classes
                href=url
            >
                {children()}
            </a>
        }
        .into_any()
    } else {
        view! {
            <button
                data-slot="sidebar-menu-button"
                data-sidebar="menu-button"
                data-size=size_str
                data-active=move || is_active.get().unwrap_or(false).then_some("true")
                aria-current=move || is_active.get().unwrap_or(false).then_some("page")
                class=classes
            >
                {children()}
            </button>
        }
        .into_any()
    };

    if let Some(label) = tooltip {
        let sidebar_ctx = expect_context::<SidebarContext>();
        let label = StoredValue::new(label);
        view! {
            <Tooltip>
                <TooltipTrigger>
                    {button}
                </TooltipTrigger>
                <Show when=move || !sidebar_ctx.open.get()>
                    <TooltipContent side=TooltipSide::Right>
                        {label.get_value()}
                    </TooltipContent>
                </Show>
            </Tooltip>
        }
        .into_any()
    } else {
        button
    }
}

// ── SidebarMenuAction ─────────────────────────────────────────────────────

/// A secondary action button floating to the right of a `SidebarMenuButton`.
///
/// Set `show_on_hover=true` to hide at rest and reveal only on hover/focus.
#[component]
pub fn SidebarMenuAction(
    #[prop(optional)] show_on_hover: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let hover_class = if show_on_hover {
        "group-focus-within/menu-item:opacity-100 group-hover/menu-item:opacity-100 \
         peer-data-[active=true]/menu-button:text-sidebar-accent-foreground \
         data-[state=open]:opacity-100 md:opacity-0"
    } else {
        ""
    };

    let classes = format!("{} {} {}", SIDEBAR_MENU_ACTION_BASE, hover_class, class);

    view! {
        <button
            data-slot="sidebar-menu-action"
            data-sidebar="menu-action"
            class=classes
        >
            {children()}
        </button>
    }
}

// ── SidebarMenuBadge ──────────────────────────────────────────────────────

/// A numeric or text badge overlaid on the right of a `SidebarMenuItem`.
#[component]
pub fn SidebarMenuBadge(
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let classes = format!("{} {}", SIDEBAR_MENU_BADGE_BASE, class);

    view! {
        <div
            data-slot="sidebar-menu-badge"
            data-sidebar="menu-badge"
            class=classes
        >
            {children()}
        </div>
    }
}

// ── SidebarMenuSkeleton ───────────────────────────────────────────────────

/// Loading placeholder for a `SidebarMenuItem`. Optionally shows an icon skeleton.
#[component]
pub fn SidebarMenuSkeleton(
    #[prop(optional)] show_icon: bool,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let classes = format!("{} {}", SIDEBAR_MENU_SKELETON_BASE, class);

    // Width is fixed at a representative value; in React this is randomised
    // per-mount. A static value avoids hydration mismatches.
    let width = "60%";

    view! {
        <div
            data-slot="sidebar-menu-skeleton"
            data-sidebar="menu-skeleton"
            class=classes
        >
            <Show when=move || show_icon>
                <div class="cn-skeleton cn-sidebar-menu-skeleton-icon size-4 shrink-0" data-sidebar="menu-skeleton-icon"/>
            </Show>
            <div
                class="cn-skeleton cn-sidebar-menu-skeleton-text flex-1 max-w-(--skeleton-width)"
                data-sidebar="menu-skeleton-text"
                style=format!("--skeleton-width: {}", width)
            />
        </div>
    }
}

// ── SidebarMenuSub ────────────────────────────────────────────────────────

/// A nested sub-menu list below a `SidebarMenuItem`.
#[component]
pub fn SidebarMenuSub(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", SIDEBAR_MENU_SUB_BASE, class);

    view! {
        <ul data-slot="sidebar-menu-sub" data-sidebar="menu-sub" class=classes>
            {children()}
        </ul>
    }
}

// ── SidebarMenuSubItem ────────────────────────────────────────────────────

/// `<li>` wrapper for items inside `SidebarMenuSub`.
#[component]
pub fn SidebarMenuSubItem(
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let classes = format!("{} {}", SIDEBAR_MENU_SUB_ITEM_BASE, class);

    view! {
        <li data-slot="sidebar-menu-sub-item" data-sidebar="menu-sub-item" class=classes>
            {children()}
        </li>
    }
}

// ── SidebarMenuSubButton ──────────────────────────────────────────────────

/// Link button inside `SidebarMenuSub`. Renders an `<a>` by default.
///
/// - `size` is `Sm` or `Md` (default).
/// - `is_active` marks the active sub-item.
#[component]
pub fn SidebarMenuSubButton(
    #[prop(optional)] size: SidebarMenuSubButtonSize,
    #[prop(optional, into)] is_active: MaybeProp<bool>,
    #[prop(optional, into)] href: Option<String>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let size_str = size.as_str();
    let classes = format!("{} {}", SIDEBAR_MENU_SUB_BUTTON_BASE, class);

    let url = href.unwrap_or_default();

    view! {
        <a
            data-slot="sidebar-menu-sub-button"
            data-sidebar="menu-sub-button"
            data-size=size_str
            data-active=move || is_active.get().unwrap_or(false).then_some("true")
            class=classes
            href=url
        >
            {children()}
        </a>
    }
}
