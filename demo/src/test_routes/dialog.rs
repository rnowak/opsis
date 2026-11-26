use leptos::prelude::*;
use leptos_opsis::button::{Button, ButtonVariant};
use leptos_opsis::dialog::*;
use leptos_opsis::input::Input;

#[component]
pub fn DialogTest() -> impl IntoView {
    let open = RwSignal::new(false);
    let action_clicked = RwSignal::new(false);
    let veto_open = RwSignal::new(false);
    let veto_requests = RwSignal::new(String::new());

    view! {
        <div class="p-8 space-y-4" data-testid="dialog-page">
            <Button
                on:click=move |_| open.set(true)
                attr:data-testid="dialog-trigger"
            >
                "Open Dialog"
            </Button>

            <p data-testid="dialog-action-status">
                {move || if action_clicked.get() { "Action performed" } else { "No action yet" }}
            </p>

            <Dialog open on_open_change=Callback::new(move |v| open.set(v))>
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle>"Test Dialog"</DialogTitle>
                        <DialogDescription>"This is a test dialog with focusable elements."</DialogDescription>
                    </DialogHeader>
                    <div class="space-y-4 py-4">
                        <Input
                            attr:placeholder="First input"
                            attr:data-testid="dialog-input-1"
                        />
                        <Input
                            attr:placeholder="Second input"
                            attr:data-testid="dialog-input-2"
                        />
                    </div>
                    <DialogFooter>
                        <Button
                            variant=ButtonVariant::Outline
                            on:click=move |_| open.set(false)
                            attr:data-testid="dialog-cancel"
                        >
                            "Cancel"
                        </Button>
                        <Button
                            on:click=move |_| {
                                action_clicked.set(true);
                                open.set(false);
                            }
                            attr:data-testid="dialog-confirm"
                        >
                            "Confirm"
                        </Button>
                    </DialogFooter>
                </DialogContent>
            </Dialog>

            <Dialog
                open=veto_open
                on_open_change=Callback::new(move |v| {
                    veto_requests.update(|r| r.push_str(if v { "open;" } else { "close;" }));
                    if v {
                        veto_open.set(true);
                    }
                })
            >
                <DialogTrigger>
                    <Button attr:data-testid="veto-trigger">"Open veto"</Button>
                </DialogTrigger>
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle>"Veto dialog"</DialogTitle>
                    </DialogHeader>
                    <DialogFooter>
                        <DialogClose>
                            <Button attr:data-testid="veto-cancel">"Cancel"</Button>
                        </DialogClose>
                    </DialogFooter>
                </DialogContent>
            </Dialog>
            <p data-testid="veto-requests">{move || veto_requests.get()}</p>
        </div>
    }
}
