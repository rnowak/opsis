use leptos::prelude::*;
use leptos_opsis::button::Button;
use leptos_opsis::tooltip::*;

#[component]
pub fn TooltipTest() -> impl IntoView {
    view! {
        <div class="p-8 space-y-4" data-testid="tooltip-page">
            <TooltipProvider>
                <Tooltip>
                    <TooltipTrigger>
                        <Button attr:data-testid="tooltip-trigger">"Hover me"</Button>
                    </TooltipTrigger>
                    <TooltipContent>
                        <p data-testid="tooltip-content">"Tooltip text"</p>
                    </TooltipContent>
                </Tooltip>
            </TooltipProvider>

            // A second tooltip for testing multiple instances
            <TooltipProvider>
                <Tooltip>
                    <TooltipTrigger>
                        <Button attr:data-testid="tooltip-trigger-2">"Another trigger"</Button>
                    </TooltipTrigger>
                    <TooltipContent>
                        <p data-testid="tooltip-content-2">"Second tooltip"</p>
                    </TooltipContent>
                </Tooltip>
            </TooltipProvider>
        </div>
    }
}
