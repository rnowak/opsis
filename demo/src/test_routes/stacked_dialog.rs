use leptos::prelude::*;
use leptos_opsis::button::{Button, ButtonVariant};
use leptos_opsis::dialog::*;
use leptos_opsis::input::Input;

/// Test route for stacked dialogs — simulates the "unsaved changes" pattern:
/// An edit dialog with inputs, and a confirmation dialog that appears on top.
#[component]
pub fn StackedDialogTest() -> impl IntoView {
    let edit_open = RwSignal::new(false);
    let confirm_open = RwSignal::new(false);

    view! {
        <div class="p-8 space-y-4" data-testid="stacked-dialog-page">
            <Button
                on:click=move |_| edit_open.set(true)
                attr:data-testid="open-edit-dialog"
            >
                "Open Edit Dialog"
            </Button>

            // Main edit dialog with inputs
            <Dialog open=edit_open on_open_change=Callback::new(move |v| edit_open.set(v))>
                <DialogContent show_close_button=false>
                    <DialogHeader>
                        <DialogTitle>"Edit Draft"</DialogTitle>
                        <DialogDescription>"Make changes below."</DialogDescription>
                    </DialogHeader>
                    <div class="space-y-4 py-4">
                        <Input
                            attr:placeholder="Title"
                            attr:data-testid="edit-input-1"
                        />
                        <Input
                            attr:placeholder="Description"
                            attr:data-testid="edit-input-2"
                        />
                    </div>
                    <DialogFooter>
                        <Button
                            variant=ButtonVariant::Outline
                            on:click=move |_| confirm_open.set(true)
                            attr:data-testid="edit-cancel"
                        >
                            "Cancel (triggers confirm)"
                        </Button>
                        <Button
                            on:click=move |_| edit_open.set(false)
                            attr:data-testid="edit-save"
                        >
                            "Save"
                        </Button>
                    </DialogFooter>
                </DialogContent>
            </Dialog>

            // Confirmation dialog (stacked on top)
            <Dialog open=confirm_open on_open_change=Callback::new(move |v| confirm_open.set(v))>
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle>"Unsaved Changes"</DialogTitle>
                        <DialogDescription>"You have unsaved changes. Discard them?"</DialogDescription>
                    </DialogHeader>
                    <DialogFooter>
                        <Button
                            variant=ButtonVariant::Outline
                            on:click=move |_| confirm_open.set(false)
                            attr:data-testid="confirm-keep-editing"
                        >
                            "Keep Editing"
                        </Button>
                        <Button
                            variant=ButtonVariant::Destructive
                            on:click=move |_| {
                                confirm_open.set(false);
                                edit_open.set(false);
                            }
                            attr:data-testid="confirm-discard"
                        >
                            "Discard"
                        </Button>
                    </DialogFooter>
                </DialogContent>
            </Dialog>
        </div>
    }
}
