use leptos::prelude::*;
use leptos_opsis::radio_group::*;

#[component]
pub fn RadioGroupTest() -> impl IntoView {
    let value = RwSignal::new("option-1".to_string());

    view! {
        <div class="p-8 space-y-4" data-testid="radio-group-page">
            <RadioGroup
                value
                on_value_change=Callback::new(move |v| value.set(v))
                attr:data-testid="radio-group"
            >
                <RadioGroupItem value="option-1" attr:data-testid="radio-item-1" attr:aria-label="Option 1" />
                <RadioGroupItem value="option-2" attr:data-testid="radio-item-2" attr:aria-label="Option 2" />
                <RadioGroupItem value="option-3" attr:data-testid="radio-item-3" attr:aria-label="Option 3" />
            </RadioGroup>

            <p data-testid="radio-value">
                {move || format!("Selected: {}", value.get())}
            </p>
        </div>
    }
}
