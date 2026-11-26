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

#[component]
pub fn SelectDynamicTest() -> impl IntoView {
    let dyn_value = RwSignal::new("a".to_string());
    let dyn_disabled = RwSignal::new(false);
    let dyn_items = RwSignal::new(vec![
        ("a".to_string(), "Alpha".to_string()),
        ("b".to_string(), "Beta".to_string()),
    ]);

    view! {
        <div class="p-8 space-y-4" data-testid="select-dynamic-page">
            <Select value=dyn_value disabled=dyn_disabled>
                <SelectTrigger class="w-60" attr:data-testid="dyn-trigger">
                    <SelectValue placeholder="Dynamic" />
                </SelectTrigger>
                <SelectContent>
                    <For
                        each=move || dyn_items.get()
                        key=|(k, _)| k.clone()
                        children=move |(k, label)| {
                            view! { <SelectItem value=k text_value=label.clone()>{label}</SelectItem> }
                        }
                    />
                </SelectContent>
            </Select>
            <button data-testid="dyn-remove" on:click=move |_| dyn_items.set(vec![])>"Remove"</button>
            <button
                data-testid="dyn-disable"
                on:click=move |_| dyn_disabled.update(|d| *d = !*d)
            >"Toggle disabled"</button>
            <p data-testid="dyn-value">{move || dyn_value.get()}</p>
        </div>
    }
}
