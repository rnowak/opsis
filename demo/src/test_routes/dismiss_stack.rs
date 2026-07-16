use leptos::prelude::*;
use leptos_opsis::button::Button;
use leptos_opsis::dialog::*;
use leptos_opsis::dropdown_menu::*;

/// Test route for layered dismiss behavior.
/// A Dialog containing a Dropdown — Escape should close Dropdown first,
/// then Dialog on second press.
#[component]
pub fn DismissStackTest() -> impl IntoView {
    let dialog_open = RwSignal::new(false);

    view! {
        <div class="p-8 space-y-4" data-testid="dismiss-stack-page">
            <Button
                on:click=move |_| dialog_open.set(true)
                attr:data-testid="open-dialog"
            >
                "Open Dialog"
            </Button>

            <Dialog open=dialog_open>
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle>"Dialog with Dropdown"</DialogTitle>
                    </DialogHeader>
                    <div class="space-y-4" data-testid="dialog-body">
                        <p>"This dialog contains a dropdown menu."</p>

                        <DropdownMenu>
                            <DropdownMenuTrigger>
                                <Button attr:data-testid="dropdown-trigger">"Open Dropdown"</Button>
                            </DropdownMenuTrigger>
                            <DropdownMenuContent>
                                <DropdownMenuItem attr:data-testid="dropdown-item-1">
                                    "Item 1"
                                </DropdownMenuItem>
                                <DropdownMenuItem attr:data-testid="dropdown-item-2">
                                    "Item 2"
                                </DropdownMenuItem>
                            </DropdownMenuContent>
                        </DropdownMenu>
                    </div>
                </DialogContent>
            </Dialog>

            <p data-testid="dialog-state">
                {move || if dialog_open.get() { "dialog:open" } else { "dialog:closed" }}
            </p>
        </div>
    }
}
