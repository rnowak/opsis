use leptos::prelude::*;

use super::SidebarContext;

// ── Class Consts ──────────────────────────────────────────────────────────

const SIDEBAR_TRIGGER_BASE: &str = "size-7 shrink-0 items-center justify-center rounded-md \
     hover:bg-accent hover:text-accent-foreground \
     focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";

const SIDEBAR_RAIL_BASE: &str = "cn-sidebar-rail absolute inset-y-0 z-20 hidden w-4 -translate-x-1/2 \
     transition-all ease-linear \
     group-data-[side=left]:-right-4 group-data-[side=right]:left-0 \
     after:absolute after:inset-y-0 after:left-1/2 after:w-[2px] \
     in-data-[side=left]:cursor-w-resize in-data-[side=right]:cursor-e-resize \
     [[data-side=left][data-state=collapsed]_&]:cursor-e-resize \
     [[data-side=right][data-state=collapsed]_&]:cursor-w-resize \
     group-data-[collapsible=offcanvas]:translate-x-0 \
     group-data-[collapsible=offcanvas]:after:left-full \
     hover:group-data-[collapsible=offcanvas]:bg-sidebar \
     [[data-side=left][data-collapsible=offcanvas]_&]:-right-2 \
     [[data-side=right][data-collapsible=offcanvas]_&]:-left-2 \
     sm:flex";

const SIDEBAR_INSET_BASE: &str =
    "cn-sidebar-inset relative flex w-full flex-1 flex-col bg-background";

const SIDEBAR_INPUT_BASE: &str = "cn-sidebar-input";

const SIDEBAR_HEADER_BASE: &str = "cn-sidebar-header flex flex-col";

const SIDEBAR_FOOTER_BASE: &str = "cn-sidebar-footer flex flex-col";

const SIDEBAR_SEPARATOR_BASE: &str = "cn-sidebar-separator w-auto";

const SIDEBAR_CONTENT_BASE: &str = "cn-sidebar-content flex min-h-0 flex-1 flex-col overflow-auto \
     group-data-[collapsible=icon]:overflow-hidden";

const SIDEBAR_GROUP_BASE: &str = "cn-sidebar-group relative flex w-full min-w-0 flex-col";

const SIDEBAR_GROUP_LABEL_BASE: &str =
    "cn-sidebar-group-label flex shrink-0 items-center outline-hidden";

const SIDEBAR_GROUP_ACTION_BASE: &str = "cn-sidebar-group-action flex aspect-square items-center justify-center \
     outline-hidden transition-transform \
     after:absolute after:-inset-2 md:after:hidden \
     group-data-[collapsible=icon]:hidden";

const SIDEBAR_GROUP_CONTENT_BASE: &str = "cn-sidebar-group-content w-full";

// ── SidebarTrigger ────────────────────────────────────────────────────────

/// Button that toggles the sidebar.
///
/// On desktop (`md:` and up) renders a PanelLeft icon that collapses/expands
/// the sidebar in place. On mobile (below `md:`) renders a hamburger Menu
/// icon that opens/closes the sidebar as a Sheet overlay.
#[component]
pub fn SidebarTrigger(
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ctx = expect_context::<SidebarContext>();

    // If custom children are provided, render a single button that toggles
    // the desktop sidebar (backwards compatible).
    if let Some(ch) = children {
        let classes = format!("{} inline-flex {}", SIDEBAR_TRIGGER_BASE, class);
        return view! {
            <button
                data-slot="sidebar-trigger"
                data-sidebar="trigger"
                class=classes
                on:click=move |_| ctx.toggle()
                aria-label="Toggle Sidebar"
            >
                {ch()}
            </button>
        }
        .into_any();
    }

    let desktop_classes = format!("{} hidden md:inline-flex {}", SIDEBAR_TRIGGER_BASE, class);
    let mobile_classes = format!("{} inline-flex md:hidden {}", SIDEBAR_TRIGGER_BASE, class);

    view! {
        // Desktop trigger — collapses/expands sidebar in place
        <button
            data-slot="sidebar-trigger"
            data-sidebar="trigger"
            class=desktop_classes
            on:click=move |_| ctx.toggle()
            aria-label="Toggle Sidebar"
        >
            // PanelLeft icon (Lucide)
            <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16"
                viewBox="0 0 24 24" fill="none" stroke="currentColor"
                stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                <rect width="18" height="18" x="3" y="3" rx="2"/>
                <path d="M9 3v18"/>
            </svg>
            <span class="sr-only">"Toggle Sidebar"</span>
        </button>

        // Mobile trigger — opens sidebar as sheet overlay
        <button
            data-slot="sidebar-trigger"
            data-sidebar="trigger"
            class=mobile_classes
            on:click=move |_| ctx.toggle_mobile()
            aria-label="Open Menu"
        >
            // Menu icon (Lucide hamburger)
            <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16"
                viewBox="0 0 24 24" fill="none" stroke="currentColor"
                stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                <path d="M4 5h16"/>
                <path d="M4 12h16"/>
                <path d="M4 19h16"/>
            </svg>
            <span class="sr-only">"Open Menu"</span>
        </button>
    }
    .into_any()
}

// ── SidebarRail ───────────────────────────────────────────────────────────

/// Thin clickable rail along the sidebar edge — toggles collapse on click.
#[component]
pub fn SidebarRail(#[prop(optional, into)] class: String) -> impl IntoView {
    let ctx = expect_context::<SidebarContext>();
    let classes = format!("{} {}", SIDEBAR_RAIL_BASE, class);

    view! {
        <button
            data-slot="sidebar-rail"
            data-sidebar="rail"
            aria-label="Toggle Sidebar"
            tabindex="-1"
            title="Toggle Sidebar"
            class=classes
            on:click=move |_| ctx.toggle()
        />
    }
}

// ── SidebarInset ──────────────────────────────────────────────────────────

/// Main content area to use alongside `SidebarVariant::Inset`.
#[component]
pub fn SidebarInset(
    #[prop(optional, into)] class: String,
    /// HTML `id` attribute for the `<main>` element (e.g. for skip-link targets).
    #[prop(optional, into)]
    id: String,
    children: Children,
) -> impl IntoView {
    let classes = format!("{} {}", SIDEBAR_INSET_BASE, class);
    let id_attr = if id.is_empty() { None } else { Some(id) };

    view! {
        <main data-slot="sidebar-inset" class=classes id=id_attr>
            {children()}
        </main>
    }
}

// ── SidebarInput ──────────────────────────────────────────────────────────

/// A search / filter input styled for sidebar use.
#[component]
pub fn SidebarInput(
    #[prop(optional, into)] placeholder: String,
    #[prop(optional, into)] class: String,
    #[prop(optional)] r#type: Option<&'static str>,
) -> impl IntoView {
    let classes = format!("{} {}", SIDEBAR_INPUT_BASE, class);
    let input_type = r#type.unwrap_or("text");

    view! {
        <input
            data-slot="sidebar-input"
            data-sidebar="input"
            class=classes
            type=input_type
            placeholder=placeholder
        />
    }
}

// ── SidebarHeader ─────────────────────────────────────────────────────────

/// Sticky header area inside the sidebar.
#[component]
pub fn SidebarHeader(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", SIDEBAR_HEADER_BASE, class);

    view! {
        <div data-slot="sidebar-header" data-sidebar="header" class=classes>
            {children()}
        </div>
    }
}

// ── SidebarFooter ─────────────────────────────────────────────────────────

/// Sticky footer area inside the sidebar.
#[component]
pub fn SidebarFooter(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", SIDEBAR_FOOTER_BASE, class);

    view! {
        <div data-slot="sidebar-footer" data-sidebar="footer" class=classes>
            {children()}
        </div>
    }
}

// ── SidebarSeparator ──────────────────────────────────────────────────────

/// A horizontal rule inside the sidebar, using sidebar-border color.
#[component]
pub fn SidebarSeparator(#[prop(optional, into)] class: String) -> impl IntoView {
    let classes = format!("{} {}", SIDEBAR_SEPARATOR_BASE, class);

    view! {
        <div
            data-slot="sidebar-separator"
            data-sidebar="separator"
            role="separator"
            class=classes
        />
    }
}

// ── SidebarContent ────────────────────────────────────────────────────────

/// Scrollable content area — place `SidebarGroup` components here.
#[component]
pub fn SidebarContent(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", SIDEBAR_CONTENT_BASE, class);

    view! {
        <div data-slot="sidebar-content" data-sidebar="content" class=classes>
            {children()}
        </div>
    }
}

// ── SidebarGroup ──────────────────────────────────────────────────────────

/// A labelled section within `SidebarContent`.
#[component]
pub fn SidebarGroup(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", SIDEBAR_GROUP_BASE, class);

    view! {
        <div data-slot="sidebar-group" data-sidebar="group" class=classes>
            {children()}
        </div>
    }
}

// ── SidebarGroupLabel ─────────────────────────────────────────────────────

/// Section label at the top of a `SidebarGroup`. Hides when collapsed to icons.
#[component]
pub fn SidebarGroupLabel(
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let classes = format!("{} {}", SIDEBAR_GROUP_LABEL_BASE, class);

    view! {
        <div
            data-slot="sidebar-group-label"
            data-sidebar="group-label"
            class=classes
        >
            {children()}
        </div>
    }
}

// ── SidebarGroupAction ────────────────────────────────────────────────────

/// Action button in the top-right of a `SidebarGroup` header (e.g. a + button).
#[component]
pub fn SidebarGroupAction(
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let classes = format!("{} {}", SIDEBAR_GROUP_ACTION_BASE, class);

    view! {
        <button
            data-slot="sidebar-group-action"
            data-sidebar="group-action"
            class=classes
        >
            {children()}
        </button>
    }
}

// ── SidebarGroupContent ───────────────────────────────────────────────────

/// Container for the content of a `SidebarGroup` (typically a `SidebarMenu`).
#[component]
pub fn SidebarGroupContent(
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let classes = format!("{} {}", SIDEBAR_GROUP_CONTENT_BASE, class);

    view! {
        <div
            data-slot="sidebar-group-content"
            data-sidebar="group-content"
            class=classes
        >
            {children()}
        </div>
    }
}
