use leptos::prelude::*;
use leptos_opsis::switch::Switch;

#[component]
pub fn SwitchTest() -> impl IntoView {
    let checked = RwSignal::new(false);

    view! {
        <div class="p-8 space-y-4" data-testid="switch-page">
            <Switch
                checked
                on_checked_change=Callback::new(move |v| checked.set(v))
                attr:data-testid="switch"
                attr:aria-label="Toggle setting"
            />

            <p data-testid="switch-state">
                {move || if checked.get() { "State: on" } else { "State: off" }}
            </p>
        </div>
    }
}
