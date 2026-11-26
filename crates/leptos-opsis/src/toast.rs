use leptos::prelude::*;

use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::icons::*;
use crate::live_region::{LiveRegion, LiveRegionPoliteness};

// ---------------------------------------------------------------------------
// Toast variant
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToastVariant {
    #[default]
    Default,
    Success,
    Info,
    Warning,
    Error,
}

impl ToastVariant {
    fn icon_view(&self) -> Option<AnyView> {
        match self {
            Self::Default => None,
            Self::Success => Some(
                view! { <CircleCheckIcon size=16 class="text-emerald-500 shrink-0" /> }.into_any(),
            ),
            Self::Info => {
                Some(view! { <InfoIcon size=16 class="text-blue-500 shrink-0" /> }.into_any())
            }
            Self::Warning => Some(
                view! { <TriangleAlertIcon size=16 class="text-amber-500 shrink-0" /> }.into_any(),
            ),
            Self::Error => {
                Some(view! { <OctagonXIcon size=16 class="text-red-500 shrink-0" /> }.into_any())
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Toast data
// ---------------------------------------------------------------------------

#[derive(Clone)]
pub struct ToastData {
    pub id: u64,
    pub title: String,
    pub description: Option<String>,
    pub variant: ToastVariant,
    pub duration_ms: u64,
    /// Tracks whether this toast is in "dismissing" state (exit animation).
    pub dismissing: RwSignal<bool>,
}

// ---------------------------------------------------------------------------
// Toast context — provides the queue and dispatch function
// ---------------------------------------------------------------------------

#[derive(Clone)]
pub struct ToastContext {
    toasts: RwSignal<Vec<ToastData>>,
    next_id: RwSignal<u64>,
    polite: RwSignal<String>,
    assertive: RwSignal<String>,
}

impl ToastContext {
    fn new() -> Self {
        Self {
            toasts: RwSignal::new(Vec::new()),
            next_id: RwSignal::new(1),
            polite: RwSignal::new(String::new()),
            assertive: RwSignal::new(String::new()),
        }
    }

    /// Add a toast and return its id.
    fn push(
        &self,
        title: String,
        description: Option<String>,
        variant: ToastVariant,
        duration_ms: u64,
    ) -> u64 {
        let id = self.next_id.get_untracked();
        self.next_id.set(id + 1);
        let toast = ToastData {
            id,
            title,
            description,
            variant,
            duration_ms,
            dismissing: RwSignal::new(false),
        };
        // Persistent live regions announce only the new toast. A zero-width
        // suffix on alternate ids lets an identical repeat be announced again.
        let mut text = toast.title.clone();
        if let Some(d) = &toast.description {
            text.push_str(". ");
            text.push_str(d);
        }
        if id % 2 == 0 {
            text.push('\u{200B}');
        }
        let region = if variant == ToastVariant::Error {
            self.assertive
        } else {
            self.polite
        };
        let _ = region.try_set(text);
        self.toasts.update(|v| v.push(toast));
        id
    }

    fn dismiss(&self, id: u64) {
        // Mark as dismissing (triggers exit animation).
        if let Some(t) = self
            .toasts
            .try_read_untracked()
            .and_then(|v| v.iter().find(|t| t.id == id).cloned())
        {
            let _ = t.dismissing.try_set(true);
        }
        // Remove after animation duration.
        let toasts = self.toasts;
        set_timeout(
            move || {
                let _ = toasts.try_update(|v| v.retain(|t| t.id != id));
            },
            std::time::Duration::from_millis(150),
        );
    }
}

// ---------------------------------------------------------------------------
// Public toast dispatch functions
// ---------------------------------------------------------------------------

/// Show a default toast.
pub fn toast(title: impl Into<String>) {
    toast_with(title, None, ToastVariant::Default, 4000);
}

/// Show a toast with a description.
pub fn toast_desc(title: impl Into<String>, description: impl Into<String>) {
    toast_with(title, Some(description.into()), ToastVariant::Default, 4000);
}

/// Show a success toast.
pub fn toast_success(title: impl Into<String>) {
    toast_with(title, None, ToastVariant::Success, 4000);
}

/// Show an error toast.
pub fn toast_error(title: impl Into<String>) {
    toast_with(title, None, ToastVariant::Error, 4000);
}

/// Show a warning toast.
pub fn toast_warning(title: impl Into<String>) {
    toast_with(title, None, ToastVariant::Warning, 4000);
}

/// Show an info toast.
pub fn toast_info(title: impl Into<String>) {
    toast_with(title, None, ToastVariant::Info, 4000);
}

/// Full-control toast dispatch.
pub fn toast_with(
    title: impl Into<String>,
    description: Option<String>,
    variant: ToastVariant,
    duration_ms: u64,
) {
    let ctx = expect_context::<ToastContext>();
    let id = ctx.push(title.into(), description, variant, duration_ms);

    // Auto-dismiss after duration.
    if duration_ms > 0 {
        let ctx2 = ctx.clone();
        set_timeout(
            move || ctx2.dismiss(id),
            std::time::Duration::from_millis(duration_ms),
        );
    }
}

/// Manually dismiss a toast by id.
pub fn toast_dismiss(id: u64) {
    let ctx = expect_context::<ToastContext>();
    ctx.dismiss(id);
}

// ---------------------------------------------------------------------------
// Toaster — the rendering component
// ---------------------------------------------------------------------------

/// Base structural classes for the toast container (viewport).
const TOASTER_BASE: &str = "fixed bottom-0 right-0 z-[100] flex max-h-screen w-full flex-col-reverse gap-2 p-4 sm:max-w-[420px]";

/// Base classes for each individual toast. CN class `cn-toast` provides the
/// border-radius; we add structure + appearance here.
const TOAST_BASE: &str = "cn-toast group pointer-events-auto relative flex w-full items-start gap-3 overflow-hidden border bg-popover p-4 text-popover-foreground shadow-lg";

/// Renders the toast stack. Place once at the app root, inside `ThemeProvider`.
///
/// ```rust,ignore
/// use ui::toast::Toaster;
/// view! { <Toaster /> }
/// ```
#[component]
pub fn Toaster() -> impl IntoView {
    let ctx = ToastContext::new();
    provide_context(ctx.clone());

    let polite = ctx.polite;
    let assertive = ctx.assertive;

    view! {
        <LiveRegion message=polite role="status" />
        <LiveRegion message=assertive politeness=LiveRegionPoliteness::Assertive role="alert" />
        <ul data-slot="toaster" class=TOASTER_BASE role="region" aria-label="Notifications" tabindex="-1">
            <For
                each=move || ctx.toasts.get()
                key=|t| t.id
                let(toast)
            >
                <ToastItem toast=toast />
            </For>
        </ul>
    }
}

// ---------------------------------------------------------------------------
// Single toast item
// ---------------------------------------------------------------------------

#[component]
fn ToastItem(toast: ToastData) -> impl IntoView {
    let id = toast.id;
    let dismissing = toast.dismissing;

    let anim_class = move || {
        if dismissing.get() {
            "animate-out fade-out-0 slide-out-to-right-full duration-150"
        } else {
            "animate-in fade-in-0 slide-in-from-bottom-full duration-300"
        }
    };

    let icon = toast.variant.icon_view();

    view! {
        <li
            data-slot="toast"
            class=move || format!("{} {}", TOAST_BASE, anim_class())
        >
            {icon}
            <div class="flex-1 grid gap-1">
                <p class="text-sm font-semibold">{toast.title}</p>
                {toast.description.map(|d| view! {
                    <p class="text-sm text-muted-foreground">{d}</p>
                })}
            </div>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconXs
                class="absolute right-2 top-2 text-muted-foreground/50 opacity-0 transition-opacity hover:text-foreground group-hover:opacity-100 focus-visible:opacity-100"
                attr:aria-label="Close"
                on:click=move |_| toast_dismiss(id)
            >
                <XIcon size=14 />
            </Button>
        </li>
    }
}
