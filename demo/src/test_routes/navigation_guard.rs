use leptos::prelude::*;
use leptos_opsis::navigation_guard::{NavigationGuard, use_navigation_guard};

#[component]
pub fn NavigationGuardTest() -> impl IntoView {
    view! {
        <NavigationGuard>
            <NavigationGuardInner />
        </NavigationGuard>
    }
}

#[component]
fn NavigationGuardInner() -> impl IntoView {
    let dirty = use_navigation_guard();
    let origin = web_sys::window()
        .and_then(|w| w.location().origin().ok())
        .unwrap_or_default();
    let deceptive = format!("{origin}.evil.test/");

    view! {
        <div class="p-8 space-y-4" data-testid="nav-guard-page">
            <button data-testid="nav-dirty" on:click=move |_| dirty.update(|d| *d = !*d)>
                {move || if dirty.get() { "dirty" } else { "clean" }}
            </button>
            <a data-testid="nav-internal" href="/test/switch">"Internal"</a>
            <a data-testid="nav-deceptive" href=deceptive>"Deceptive origin"</a>
        </div>
    }
}
