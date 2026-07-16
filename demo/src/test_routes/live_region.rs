use leptos::prelude::*;
use leptos_opsis::live_region::{LiveRegion, LiveRegionPoliteness};

#[component]
pub fn LiveRegionTest() -> impl IntoView {
    let announcement = RwSignal::new(String::new());
    let assertive_msg = RwSignal::new(String::new());

    view! {
        <div class="p-8 space-y-4" data-testid="live-region-page">
            <button
                data-testid="announce-polite"
                on:click=move |_| announcement.set("Item added successfully".into())
            >
                "Announce (polite)"
            </button>

            <button
                data-testid="announce-assertive"
                on:click=move |_| assertive_msg.set("Error: connection lost".into())
            >
                "Announce (assertive)"
            </button>

            <button
                data-testid="announce-clear"
                on:click=move |_| {
                    announcement.set(String::new());
                    assertive_msg.set(String::new());
                }
            >
                "Clear"
            </button>

            <LiveRegion message=Signal::derive(move || announcement.get()) />
            <LiveRegion
                message=Signal::derive(move || assertive_msg.get())
                politeness=LiveRegionPoliteness::Assertive
                role="alert".to_string()
            />
        </div>
    }
}
