use leptos::prelude::*;
use leptos_opsis::button::Button;
use leptos_opsis::dialog::*;
use leptos_opsis::popover::*;
use leptos_opsis::sheet::*;
use leptos_opsis::tooltip::*;

/// Test route for floating viewport clamping and tooltip click-suppression.
///
/// Uses inline `style` for edge placement so we don't depend on Tailwind
/// scanning/compiling `fixed`/`bottom-*`/`right-*` classes, and avoids
/// the CSS containing-block gotcha from ancestor transforms.
#[component]
pub fn FloatingEdgesTest() -> impl IntoView {
    let dialog_open = RwSignal::new(false);

    view! {
        <div data-testid="floating-edges-page" style="padding:32px;">
            // --- Tooltip + Dialog click suppression test ---
            <div style="margin-bottom:32px;">
                <TooltipProvider>
                    <Tooltip>
                        <TooltipTrigger>
                            <Button
                                on:click=move |_| dialog_open.set(true)
                                attr:data-testid="tooltip-dialog-trigger"
                            >
                                "Click opens dialog"
                            </Button>
                        </TooltipTrigger>
                        <TooltipContent>
                            <p>"This tooltip should hide on click"</p>
                        </TooltipContent>
                    </Tooltip>
                </TooltipProvider>
            </div>

            <Dialog open=dialog_open on_open_change=Callback::new(move |v| dialog_open.set(v))>
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle>"Test Dialog"</DialogTitle>
                    </DialogHeader>
                    <DialogFooter>
                        <Button
                            on:click=move |_| dialog_open.set(false)
                            attr:data-testid="dialog-close-btn"
                        >
                            "Close"
                        </Button>
                    </DialogFooter>
                </DialogContent>
            </Dialog>

            // --- Right edge: tooltip trigger flush to right side of viewport ---
            <div style="position:fixed;top:64px;right:0;z-index:10;">
                <TooltipProvider>
                    <Tooltip>
                        <TooltipTrigger>
                            <Button attr:data-testid="trigger-right-edge">
                                "Right edge"
                            </Button>
                        </TooltipTrigger>
                        <TooltipContent>
                            <p>"This tooltip has enough text to potentially overflow the viewport edge"</p>
                        </TooltipContent>
                    </Tooltip>
                </TooltipProvider>
            </div>

            // --- Bottom-right corner: popover trigger near bottom-right ---
            <div style="position:fixed;bottom:96px;right:96px;z-index:10;">
                <Popover>
                    <PopoverTrigger>
                        <Button attr:data-testid="trigger-bottom-right">
                            "Bottom-right popover"
                        </Button>
                    </PopoverTrigger>
                    <PopoverContent>
                        <div style="padding:16px;width:256px;" data-testid="popover-bottom-right">
                            <p>"This popover should flip up and stay within viewport bounds."</p>
                        </div>
                    </PopoverContent>
                </Popover>
            </div>

            // --- Top edge: tooltip trigger flush to top ---
            <div style="position:fixed;top:0;left:50%;z-index:10;">
                <TooltipProvider>
                    <Tooltip>
                        <TooltipTrigger>
                            <Button attr:data-testid="trigger-top-edge">
                                "Top edge"
                            </Button>
                        </TooltipTrigger>
                        <TooltipContent side=TooltipSide::Top>
                            <p>"Should flip to bottom"</p>
                        </TooltipContent>
                    </Tooltip>
                </TooltipProvider>
            </div>
        </div>
    }
}

/// A popover inside a nested scroll container, plus a Sheet opened from a Dialog
/// to check activation-ordered focus trapping across modal kinds.
#[component]
pub fn FloatingScrollTest() -> impl IntoView {
    let dialog_open = RwSignal::new(false);
    let sheet_open = RwSignal::new(false);

    view! {
        <div data-testid="floating-scroll-page" style="padding:32px;">
            <div
                data-testid="scroller"
                style="height:300px;width:400px;overflow:auto;border:1px solid gray;"
            >
                <div style="height:200px;"></div>
                <Popover>
                    <PopoverTrigger>
                        <Button attr:data-testid="scroll-popover-trigger">"Open"</Button>
                    </PopoverTrigger>
                    <PopoverContent>
                        <p data-testid="scroll-popover-body">"Follows the trigger"</p>
                    </PopoverContent>
                </Popover>
                <div style="height:800px;"></div>
            </div>

            <Button
                on:click=move |_| dialog_open.set(true)
                attr:data-testid="modal-dialog-trigger"
            >
                "Open dialog"
            </Button>
            <Dialog open=dialog_open on_open_change=Callback::new(move |v| dialog_open.set(v))>
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle>"Dialog"</DialogTitle>
                    </DialogHeader>
                    <Button
                        on:click=move |_| sheet_open.set(true)
                        attr:data-testid="modal-sheet-trigger"
                    >
                        "Open sheet"
                    </Button>
                </DialogContent>
            </Dialog>
            <Sheet open=sheet_open on_open_change=Callback::new(move |v| sheet_open.set(v))>
                <SheetContent>
                    <SheetHeader>
                        <SheetTitle>"Sheet"</SheetTitle>
                    </SheetHeader>
                    <Button attr:data-testid="sheet-action">"Sheet action"</Button>
                </SheetContent>
            </Sheet>
            <input data-testid="modal-outside-input" />
        </div>
    }
}
