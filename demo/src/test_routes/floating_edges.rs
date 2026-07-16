use leptos::prelude::*;
use leptos_opsis::button::Button;
use leptos_opsis::dialog::*;
use leptos_opsis::popover::*;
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
