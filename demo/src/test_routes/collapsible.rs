use leptos::prelude::*;
use leptos_opsis::collapsible::*;

#[component]
pub fn CollapsibleTest() -> impl IntoView {
    view! {
        <div class="p-8 space-y-4" data-testid="collapsible-page">
            <Collapsible default_open=false>
                <CollapsibleTrigger attr:data-testid="collapsible-trigger">
                    "Toggle Content"
                </CollapsibleTrigger>
                <CollapsibleContent>
                    <div data-testid="collapsible-content" class="p-4 border rounded">
                        <p>"This content is collapsible."</p>
                        <p>"It has multiple lines."</p>
                    </div>
                </CollapsibleContent>
            </Collapsible>
        </div>
    }
}
