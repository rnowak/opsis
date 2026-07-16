use leptos::prelude::*;
use leptos_opsis::button::{Button, ButtonVariant};
use leptos_opsis::input::Input;
use leptos_opsis::sheet::*;

#[component]
pub fn SheetTest() -> impl IntoView {
    let open = RwSignal::new(false);

    view! {
        <div class="p-8 space-y-4" data-testid="sheet-page">
            <Button
                on:click=move |_| open.set(true)
                attr:data-testid="sheet-trigger"
            >
                "Open Sheet"
            </Button>

            <Sheet open on_open_change=Callback::new(move |v| open.set(v))>
                <SheetContent>
                    <SheetHeader>
                        <SheetTitle>"Test Sheet"</SheetTitle>
                        <SheetDescription>"A test sheet with focusable elements."</SheetDescription>
                    </SheetHeader>
                    <div class="space-y-4 py-4">
                        <Input
                            attr:placeholder="Sheet input"
                            attr:data-testid="sheet-input"
                        />
                        <Button
                            variant=ButtonVariant::Outline
                            attr:data-testid="sheet-action"
                        >
                            "Action"
                        </Button>
                    </div>
                </SheetContent>
            </Sheet>
        </div>
    }
}
