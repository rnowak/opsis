use leptos::prelude::*;
use leptos_opsis::button::{Button, ButtonVariant};
use leptos_opsis::dropdown_menu::*;

#[component]
pub fn DropdownTest() -> impl IntoView {
    let last_action = RwSignal::new(String::new());

    view! {
        <div class="p-8 space-y-4" data-testid="dropdown-page">
            <DropdownMenu>
                <DropdownMenuTrigger>
                    <Button variant=ButtonVariant::Outline attr:data-testid="dropdown-trigger">
                        "Open Menu"
                    </Button>
                </DropdownMenuTrigger>
                <DropdownMenuContent>
                    <DropdownMenuLabel>"Actions"</DropdownMenuLabel>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem on:click=move |_| last_action.set("cut".into()) attr:data-testid="dropdown-item-cut">
                        "Cut"
                    </DropdownMenuItem>
                    <DropdownMenuItem on:click=move |_| last_action.set("copy".into()) attr:data-testid="dropdown-item-copy">
                        "Copy"
                    </DropdownMenuItem>
                    <DropdownMenuItem on:click=move |_| last_action.set("paste".into()) attr:data-testid="dropdown-item-paste">
                        "Paste"
                    </DropdownMenuItem>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem on:click=move |_| last_action.set("delete".into()) attr:data-testid="dropdown-item-delete">
                        "Delete"
                    </DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>

            <p data-testid="dropdown-last-action">
                {move || {
                    let a = last_action.get();
                    if a.is_empty() { "No action yet".to_string() } else { format!("Last action: {a}") }
                }}
            </p>
        </div>
    }
}
