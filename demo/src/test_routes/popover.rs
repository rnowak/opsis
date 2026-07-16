use leptos::prelude::*;
use leptos_opsis::button::{Button, ButtonVariant};
use leptos_opsis::input::Input;
use leptos_opsis::popover::*;

#[component]
pub fn PopoverTest() -> impl IntoView {
    view! {
        <div class="p-8 space-y-4" data-testid="popover-page">
            <Popover>
                <PopoverTrigger>
                    <Button variant=ButtonVariant::Outline attr:data-testid="popover-trigger">
                        "Open Popover"
                    </Button>
                </PopoverTrigger>
                <PopoverContent>
                    <div class="space-y-4" data-testid="popover-body">
                        <p>"Popover with interactive content:"</p>
                        <Input
                            attr:placeholder="Type here..."
                            attr:data-testid="popover-input"
                        />
                        <Button attr:data-testid="popover-action">"Action"</Button>
                    </div>
                </PopoverContent>
            </Popover>
        </div>
    }
}
