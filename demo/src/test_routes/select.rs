use leptos::prelude::*;
use leptos_opsis::select::*;

#[component]
pub fn SelectTest() -> impl IntoView {
    let value = RwSignal::new(String::new());

    view! {
        <div class="p-8 space-y-4" data-testid="select-page">
            <Select value>
                <SelectTrigger class="w-60" attr:data-testid="select-trigger">
                    <SelectValue placeholder="Choose a fruit" />
                </SelectTrigger>
                <SelectContent>
                    <SelectGroup>
                        <SelectLabel>"Fruits"</SelectLabel>
                        <SelectItem value="apple" attr:data-testid="select-item-apple">"Apple"</SelectItem>
                        <SelectItem value="banana" attr:data-testid="select-item-banana">"Banana"</SelectItem>
                        <SelectItem value="cherry" attr:data-testid="select-item-cherry">"Cherry"</SelectItem>
                    </SelectGroup>
                    <SelectSeparator />
                    <SelectGroup>
                        <SelectLabel>"Vegetables"</SelectLabel>
                        <SelectItem value="carrot" attr:data-testid="select-item-carrot">"Carrot"</SelectItem>
                        <SelectItem value="broccoli" attr:data-testid="select-item-broccoli">"Broccoli"</SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>

            <p data-testid="select-value">
                {move || {
                    let v = value.get();
                    if v.is_empty() { "No selection".to_string() } else { format!("Selected: {v}") }
                }}
            </p>
        </div>
    }
}
