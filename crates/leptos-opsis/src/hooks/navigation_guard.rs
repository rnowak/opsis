use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

use crate::button::{Button, ButtonVariant};
use crate::dialog::*;

// ── Context ──────────────────────────────────────────────────────────────

/// Context that tracks whether the current page has unsaved changes.
///
/// When `dirty` is `true`, clicking any in-app `<a>` link will show a
/// confirmation dialog before navigating.
///
/// Pages set `dirty` to `true` when edits are pending and `false` after
/// saving or discarding.
#[derive(Clone, Copy)]
pub struct NavigationGuardCtx {
    pub dirty: RwSignal<bool>,
}

/// Convenience hook to mark the current page as having unsaved changes.
///
/// Returns the `dirty` signal. Set it to `true` when edits exist, `false`
/// when saved/discarded.
///
/// ```rust,ignore
/// let dirty = use_navigation_guard();
/// // Derive from your own dirty tracking:
/// Effect::new(move || dirty.set(has_changes.get()));
/// ```
pub fn use_navigation_guard() -> RwSignal<bool> {
    expect_context::<NavigationGuardCtx>().dirty
}

// ── Component ────────────────────────────────────────────────────────────

/// Wraps a subtree and intercepts `<a>` link clicks when there are unsaved
/// changes, showing a styled confirmation dialog before navigating.
///
/// Place inside the `<Router>` and around your routes/layout. Only
/// intercepts same-origin link clicks; while dirty it also requests the
/// browser's native warning on reload/close.
///
/// **Limitations:** programmatic `use_navigate` calls, router redirects and
/// same-document Back/Forward navigation are not intercepted (the router
/// exposes no public blocker and `popstate` cannot be cancelled).
///
/// ```rust,ignore
/// <Router>
///     <NavigationGuard>
///         <Routes .../>
///     </NavigationGuard>
/// </Router>
/// ```
#[component]
pub fn NavigationGuard(children: Children) -> impl IntoView {
    let dirty = RwSignal::new(false);
    let dialog_open = RwSignal::new(false);
    let pending_href: RwSignal<Option<String>> = RwSignal::new(None);

    provide_context(NavigationGuardCtx { dirty });

    let navigate = use_navigate();

    #[cfg(feature = "hydrate")]
    {
        use leptos::wasm_bindgen::JsCast;
        use leptos::web_sys;

        // Capture phase so we run before the router's bubbling listener.
        let window_target: web_sys::EventTarget = web_sys::window().unwrap().into();
        crate::hooks::use_event_listener(
            window_target.clone(),
            "click",
            true,
            move |ev: web_sys::Event| {
                let Ok(ev) = ev.dyn_into::<web_sys::MouseEvent>() else {
                    return;
                };
                // Only intercept unmodified left-clicks (same checks as the router).
                if ev.default_prevented()
                    || ev.button() != 0
                    || ev.meta_key()
                    || ev.alt_key()
                    || ev.ctrl_key()
                    || ev.shift_key()
                {
                    return;
                }

                if !dirty.try_get_untracked().unwrap_or(false) {
                    return;
                }

                // Walk the composed path to find an <a> element.
                let path = ev.composed_path();
                let mut href = None;
                for i in 0..path.length() {
                    if let Ok(el) = path.get(i).dyn_into::<web_sys::HtmlAnchorElement>() {
                        // Skip external links (target, download, rel=external).
                        let target = el.target();
                        if !target.is_empty() {
                            return;
                        }
                        if el.has_attribute("download") {
                            return;
                        }
                        let rel = el.get_attribute("rel").unwrap_or_default();
                        if rel.split_whitespace().any(|p| p == "external") {
                            return;
                        }
                        // Skip cross-origin links.
                        // Exact origin comparison: a prefix check would accept
                        // e.g. https://example.com.evil.test.
                        let origin = web_sys::window()
                            .unwrap()
                            .location()
                            .origin()
                            .unwrap_or_default();
                        if el.origin() != origin {
                            return;
                        }
                        href = Some(format!("{}{}{}", el.pathname(), el.search(), el.hash()));
                        break;
                    }
                }

                let Some(target_href) = href else {
                    return;
                };

                // Block the navigation and show the confirmation dialog.
                ev.prevent_default();
                ev.stop_immediate_propagation();
                let _ = pending_href.try_set(Some(target_href));
                let _ = dialog_open.try_set(true);
            },
        );

        // Reload / tab close / external navigation: ask the browser for its
        // native confirmation while there are unsaved changes.
        crate::hooks::use_event_listener(window_target, "beforeunload", false, move |ev| {
            if dirty.try_get_untracked().unwrap_or(false) {
                ev.prevent_default();
            }
        });
    }

    let nav = StoredValue::new(navigate);

    view! {
        {children()}

        <Dialog open=dialog_open>
            <DialogContent show_close_button=false>
                <DialogHeader>
                    <DialogTitle>"Unsaved Changes"</DialogTitle>
                    <DialogDescription>
                        "You have unsaved changes that will be lost if you leave this page."
                    </DialogDescription>
                </DialogHeader>
                <DialogFooter>
                    <Button
                        variant=ButtonVariant::Outline
                        on:click=move |_| {
                            pending_href.set(None);
                            dialog_open.set(false);
                        }
                    >
                        "Stay"
                    </Button>
                    <Button
                        variant=ButtonVariant::Destructive
                        on:click=move |_| {
                            let href = pending_href.get_untracked().unwrap_or_default();
                            dirty.set(false);
                            dialog_open.set(false);
                            pending_href.set(None);
                            nav.with_value(|n| n(&href, Default::default()));
                        }
                    >
                        "Leave"
                    </Button>
                </DialogFooter>
            </DialogContent>
        </Dialog>
    }
}
