use leptos::prelude::*;
use leptos_opsis::command::*;

#[component]
pub fn CommandTest() -> impl IntoView {
    let last_selected = RwSignal::new(String::new());

    view! {
        <div class="p-8 space-y-4" data-testid="command-page">
            <div class="w-80 border rounded-lg" data-testid="command-container">
                <Command>
                    <CommandInput placeholder="Search..." aria_label="Search commands" attr:data-testid="command-input" />
                    <CommandList aria_label="Command options">
                        <CommandEmpty>"No results found."</CommandEmpty>
                        <CommandGroup heading="Fruits">
                            <CommandItem
                                value="apple"
                                on:click=move |_| last_selected.set("apple".into())
                                attr:data-testid="command-item-apple"
                            >
                                "Apple"
                            </CommandItem>
                            <CommandItem
                                value="banana"
                                on:click=move |_| last_selected.set("banana".into())
                                attr:data-testid="command-item-banana"
                            >
                                "Banana"
                            </CommandItem>
                            <CommandItem
                                value="cherry"
                                on:click=move |_| last_selected.set("cherry".into())
                                attr:data-testid="command-item-cherry"
                            >
                                "Cherry"
                            </CommandItem>
                        </CommandGroup>
                        <CommandSeparator />
                        <CommandGroup heading="Vegetables">
                            <CommandItem
                                value="carrot"
                                on:click=move |_| last_selected.set("carrot".into())
                                attr:data-testid="command-item-carrot"
                            >
                                "Carrot"
                            </CommandItem>
                            <CommandItem
                                value="broccoli"
                                on:click=move |_| last_selected.set("broccoli".into())
                                attr:data-testid="command-item-broccoli"
                            >
                                "Broccoli"
                            </CommandItem>
                        </CommandGroup>
                    </CommandList>
                </Command>
            </div>

            <p data-testid="command-last-selected">
                {move || {
                    let s = last_selected.get();
                    if s.is_empty() { "No selection yet".to_string() } else { format!("Selected: {s}") }
                }}
            </p>
        </div>
    }
}
