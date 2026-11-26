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

#[component]
pub fn DropdownKeyboardTest() -> impl IntoView {
    let radio = RwSignal::new("one".to_string());
    let picked = RwSignal::new(String::new());

    view! {
        <div class="p-8 space-y-4" data-testid="dropdown-keyboard-page">
            <input data-testid="outside-input" />
            <DropdownMenu>
                <DropdownMenuTrigger>
                    <Button variant=ButtonVariant::Outline attr:data-testid="kb-trigger">
                        "Open Menu"
                    </Button>
                </DropdownMenuTrigger>
                <DropdownMenuContent>
                    <DropdownMenuItem attr:data-testid="kb-first">"First"</DropdownMenuItem>
                    <DropdownMenuSub>
                        <DropdownMenuSubTrigger attr:data-testid="kb-sub-trigger">
                            "More"
                        </DropdownMenuSubTrigger>
                        <DropdownMenuSubContent>
                            <DropdownMenuItem
                                on:click=move |_| picked.set("sub-a".into())
                                attr:data-testid="kb-sub-a"
                            >
                                "Sub A"
                            </DropdownMenuItem>
                            <DropdownMenuItem attr:data-testid="kb-sub-b">"Sub B"</DropdownMenuItem>
                        </DropdownMenuSubContent>
                    </DropdownMenuSub>
                    <DropdownMenuRadioGroup value=radio>
                        <DropdownMenuRadioItem value="one" attr:data-testid="kb-radio-one">
                            "Åland"
                        </DropdownMenuRadioItem>
                        <DropdownMenuRadioItem value="two" attr:data-testid="kb-radio-two">
                            "Zebra"
                        </DropdownMenuRadioItem>
                    </DropdownMenuRadioGroup>
                </DropdownMenuContent>
            </DropdownMenu>
            <p data-testid="kb-picked">{move || picked.get()}</p>
        </div>
    }
}
