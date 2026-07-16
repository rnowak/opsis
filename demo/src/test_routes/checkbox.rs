use leptos::prelude::*;
use leptos_opsis::checkbox::Checkbox;

#[component]
pub fn CheckboxTest() -> impl IntoView {
    let checked = RwSignal::new(false);

    view! {
        <div class="p-8 space-y-4" data-testid="checkbox-page">
            // Standard checkbox
            <div>
                <Checkbox
                    checked
                    on_checked_change=Callback::new(move |v| checked.set(v))
                    attr:data-testid="checkbox"
                    attr:aria-label="Accept terms"
                />
                <p data-testid="checkbox-state">
                    {move || if checked.get() { "State: checked" } else { "State: unchecked" }}
                </p>
            </div>

            // Indeterminate checkbox
            <div>
                <Checkbox
                    indeterminate=true
                    attr:data-testid="checkbox-indeterminate"
                    attr:aria-label="Select all"
                />
            </div>
        </div>
    }
}
