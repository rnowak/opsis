use leptos::prelude::*;
use leptos_opsis::select::*;

#[component]
pub fn ScrollIntoViewTest() -> impl IntoView {
    let value = RwSignal::new(String::new());

    // Generate 26 items (A through Z) to ensure scrolling is needed
    let items: Vec<(&str, &str)> = vec![
        ("alpha", "Alpha"),
        ("bravo", "Bravo"),
        ("charlie", "Charlie"),
        ("delta", "Delta"),
        ("echo", "Echo"),
        ("foxtrot", "Foxtrot"),
        ("golf", "Golf"),
        ("hotel", "Hotel"),
        ("india", "India"),
        ("juliet", "Juliet"),
        ("kilo", "Kilo"),
        ("lima", "Lima"),
        ("mike", "Mike"),
        ("november", "November"),
        ("oscar", "Oscar"),
        ("papa", "Papa"),
        ("quebec", "Quebec"),
        ("romeo", "Romeo"),
        ("sierra", "Sierra"),
        ("tango", "Tango"),
        ("uniform", "Uniform"),
        ("victor", "Victor"),
        ("whiskey", "Whiskey"),
        ("xray", "X-ray"),
        ("yankee", "Yankee"),
        ("zulu", "Zulu"),
    ];

    view! {
        <div class="p-8 space-y-4" data-testid="scroll-into-view-page">
            <Select value>
                <SelectTrigger class="w-60" attr:data-testid="scroll-select-trigger">
                    <SelectValue placeholder="Choose a letter" />
                </SelectTrigger>
                <SelectContent>
                    {items.into_iter().map(|(val, label)| {
                        let v = val.to_string();
                        let l = label.to_string();
                        view! {
                            <SelectItem value=v.clone()>{l}</SelectItem>
                        }
                    }).collect::<Vec<_>>()}
                </SelectContent>
            </Select>

            <p data-testid="scroll-select-value">
                {move || {
                    let v = value.get();
                    if v.is_empty() { "No selection".to_string() } else { format!("Selected: {v}") }
                }}
            </p>
        </div>
    }
}
