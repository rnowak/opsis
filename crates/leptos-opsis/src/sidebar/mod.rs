mod layout;
mod menu;

pub use layout::*;
pub use menu::*;

use leptos::prelude::*;
#[cfg(feature = "hydrate")]
use leptos::wasm_bindgen::JsCast;
#[cfg(feature = "hydrate")]
use leptos::web_sys;

use crate::sheet::{Sheet, SheetContent, SheetSide};

// ── Context ───────────────────────────────────────────────────────────────

/// Shared state provided by `SidebarProvider` to all descendants.
#[derive(Clone, Copy)]
pub struct SidebarContext {
    pub open: RwSignal<bool>,
    pub open_mobile: RwSignal<bool>,
}

impl SidebarContext {
    pub fn state(&self) -> &'static str {
        // Must be a derived string — use a signal read in view! instead.
        // This helper is for non-reactive use only.
        "expanded"
    }

    pub fn toggle(&self) {
        self.open.update(|v| *v = !*v);
    }

    pub fn toggle_mobile(&self) {
        self.open_mobile.update(|v| *v = !*v);
    }
}

// ── Props Enums ───────────────────────────────────────────────────────────

#[derive(Default, Clone, Copy, PartialEq)]
pub enum SidebarSide {
    #[default]
    Left,
    Right,
}

impl SidebarSide {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
        }
    }
}

#[derive(Default, Clone, Copy, PartialEq)]
pub enum SidebarVariant {
    #[default]
    Sidebar,
    Floating,
    Inset,
}

impl SidebarVariant {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Sidebar => "sidebar",
            Self::Floating => "floating",
            Self::Inset => "inset",
        }
    }
}

#[derive(Default, Clone, Copy, PartialEq)]
pub enum SidebarCollapsible {
    #[default]
    Offcanvas,
    Icon,
    None,
}

impl SidebarCollapsible {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Offcanvas => "offcanvas",
            Self::Icon => "icon",
            Self::None => "none",
        }
    }
}

#[derive(Default, Clone, Copy, PartialEq)]
pub enum SidebarMenuButtonVariant {
    #[default]
    Default,
    Outline,
}

impl SidebarMenuButtonVariant {
    pub fn classes(&self) -> &'static str {
        match self {
            Self::Default => "cn-sidebar-menu-button-variant-default",
            Self::Outline => "cn-sidebar-menu-button-variant-outline",
        }
    }
}

#[derive(Default, Clone, Copy, PartialEq)]
pub enum SidebarMenuButtonSize {
    #[default]
    Default,
    Sm,
    Lg,
}

impl SidebarMenuButtonSize {
    pub fn classes(&self) -> &'static str {
        match self {
            Self::Default => "cn-sidebar-menu-button-size-default",
            Self::Sm => "cn-sidebar-menu-button-size-sm",
            Self::Lg => "cn-sidebar-menu-button-size-lg",
        }
    }
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
            Self::Lg => "lg",
        }
    }
}

#[derive(Default, Clone, Copy, PartialEq)]
pub enum SidebarMenuSubButtonSize {
    Sm,
    #[default]
    Md,
}

impl SidebarMenuSubButtonSize {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Md => "md",
        }
    }
}

// ── Class Consts ──────────────────────────────────────────────────────────

const SIDEBAR_WRAPPER_BASE: &str =
    "group/sidebar-wrapper flex min-h-svh w-full has-data-[variant=inset]:bg-sidebar";

const SIDEBAR_PEER_BASE: &str = "group peer hidden text-sidebar-foreground md:block";

const SIDEBAR_GAP_BASE: &str = "cn-sidebar-gap relative w-(--sidebar-width) bg-transparent \
     group-data-[collapsible=offcanvas]:w-0 group-data-[side=right]:rotate-180";

const SIDEBAR_GAP_FLOATING_EXTRA: &str =
    "group-data-[collapsible=icon]:w-[calc(var(--sidebar-width-icon)+(--spacing(4)))]";

const SIDEBAR_GAP_DEFAULT_EXTRA: &str = "group-data-[collapsible=icon]:w-(--sidebar-width-icon)";

const SIDEBAR_CONTAINER_BASE: &str = "fixed inset-y-0 z-10 hidden h-svh w-(--sidebar-width) \
     transition-[left,right,width] duration-200 ease-linear md:flex";

const SIDEBAR_CONTAINER_LEFT: &str =
    "left-0 group-data-[collapsible=offcanvas]:left-[calc(var(--sidebar-width)*-1)]";

const SIDEBAR_CONTAINER_RIGHT: &str =
    "right-0 group-data-[collapsible=offcanvas]:right-[calc(var(--sidebar-width)*-1)]";

const SIDEBAR_CONTAINER_FLOATING: &str =
    "p-2 group-data-[collapsible=icon]:w-[calc(var(--sidebar-width-icon)+(--spacing(4))+2px)]";

const SIDEBAR_CONTAINER_DEFAULT: &str = "group-data-[collapsible=icon]:w-(--sidebar-width-icon) \
     group-data-[side=left]:border-r group-data-[side=right]:border-l";

const SIDEBAR_INNER_BASE: &str = "cn-sidebar-inner flex h-full w-full flex-col";

const SIDEBAR_NONE_BASE: &str =
    "flex h-full w-(--sidebar-width) flex-col bg-sidebar text-sidebar-foreground";

// ── SidebarProvider ───────────────────────────────────────────────────────

/// Root provider — wraps the entire layout. Provides collapsible state.
///
/// `default_open` controls the initial expanded/collapsed state.
/// Use keyboard shortcut Ctrl/Cmd+B to toggle (desktop).
#[component]
pub fn SidebarProvider(
    #[prop(default = true)] default_open: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let open = RwSignal::new(default_open);
    let open_mobile = RwSignal::new(false);
    let ctx = SidebarContext { open, open_mobile };
    provide_context(ctx);

    #[cfg(feature = "hydrate")]
    {
        use leptos::prelude::Effect;
        Effect::new(move |_| {
            let Some(window) = web_sys::window() else {
                return;
            };
            let closure = wasm_bindgen::closure::Closure::<dyn Fn(web_sys::KeyboardEvent)>::wrap(
                Box::new(move |e: web_sys::KeyboardEvent| {
                    if e.key() == "b" && (e.meta_key() || e.ctrl_key()) {
                        e.prevent_default();
                        open.update(|v| *v = !*v);
                    }
                }),
            );
            let _ = window
                .add_event_listener_with_callback("keydown", closure.as_ref().unchecked_ref());
            closure.forget();
        });
    }

    let classes = format!(
        "{} {} {}",
        SIDEBAR_WRAPPER_BASE,
        class,
        "" // style vars are applied inline
    );

    view! {
        <div
            data-slot="sidebar-wrapper"
            class=classes
            style="--sidebar-width: 16rem; --sidebar-width-icon: 3rem;"
        >
            {children()}
        </div>
    }
}

// ── Sidebar ───────────────────────────────────────────────────────────────

/// The sidebar container. Manages collapsible, variant, and side.
///
/// For `SidebarVariant::Inset`, wrap main content in `SidebarInset`.
#[component]
pub fn Sidebar(
    #[prop(optional)] side: SidebarSide,
    #[prop(optional)] variant: SidebarVariant,
    #[prop(optional)] collapsible: SidebarCollapsible,
    #[prop(optional, into)] class: String,
    children: ChildrenFn,
) -> impl IntoView {
    let ctx = expect_context::<SidebarContext>();

    // Non-collapsible — simple static layout.
    if collapsible == SidebarCollapsible::None {
        let classes = format!("{} {}", SIDEBAR_NONE_BASE, class);
        return view! {
            <aside data-slot="sidebar" data-slot-type="none"
                class=classes>
                {children()}
            </aside>
        }
        .into_any();
    }

    let side_str = side.as_str();
    let variant_str = variant.as_str();
    let collapsible_str = collapsible.as_str();

    let state = move || {
        if ctx.open.get() {
            "expanded"
        } else {
            "collapsed"
        }
    };
    let collapsible_data = move || if ctx.open.get() { "" } else { collapsible_str };

    let gap_extra = match variant {
        SidebarVariant::Floating | SidebarVariant::Inset => SIDEBAR_GAP_FLOATING_EXTRA,
        SidebarVariant::Sidebar => SIDEBAR_GAP_DEFAULT_EXTRA,
    };
    let gap_classes = format!("{} {}", SIDEBAR_GAP_BASE, gap_extra);

    let container_side = match side {
        SidebarSide::Left => SIDEBAR_CONTAINER_LEFT,
        SidebarSide::Right => SIDEBAR_CONTAINER_RIGHT,
    };
    let container_variant = match variant {
        SidebarVariant::Floating | SidebarVariant::Inset => SIDEBAR_CONTAINER_FLOATING,
        SidebarVariant::Sidebar => SIDEBAR_CONTAINER_DEFAULT,
    };
    let container_classes = format!(
        "{} {} {} {}",
        SIDEBAR_CONTAINER_BASE, container_side, container_variant, class
    );

    view! {
        // Desktop sidebar (hidden on mobile)
        <aside
            data-slot="sidebar"
            data-state=state
            data-collapsible=collapsible_data
            data-variant=variant_str
            data-side=side_str
            class=SIDEBAR_PEER_BASE
        >
            // Gap — pushes main content over by the sidebar width
            <div data-slot="sidebar-gap" class=gap_classes />
            // Fixed container
            <div data-slot="sidebar-container" class=container_classes>
                <div data-sidebar="sidebar" data-slot="sidebar-inner" class=SIDEBAR_INNER_BASE>
                    {children()}
                </div>
            </div>
        </aside>

        // Mobile sidebar — Sheet overlay (hidden on desktop)
        <div class="md:hidden">
            <Sheet open=ctx.open_mobile>
                <SheetContent
                    side=SheetSide::Left
                    show_close_button=false
                    class="w-(--sidebar-width) bg-sidebar p-0 text-sidebar-foreground [&>div[data-slot=sheet-content]]:p-0"
                >
                    <div data-sidebar="sidebar" class="flex h-full w-full flex-col">
                        {children()}
                    </div>
                </SheetContent>
            </Sheet>
        </div>
    }
    .into_any()
}
