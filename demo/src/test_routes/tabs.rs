use leptos::prelude::*;
use leptos_opsis::tabs::*;

#[component]
pub fn TabsTest() -> impl IntoView {
    view! {
        <div class="p-8 space-y-4" data-testid="tabs-page">
            <Tabs default_value="tab1">
                <TabsList attr:data-testid="tabs-list">
                    <TabsTrigger value="tab1" attr:data-testid="tabs-trigger-1">"Tab One"</TabsTrigger>
                    <TabsTrigger value="tab2" attr:data-testid="tabs-trigger-2">"Tab Two"</TabsTrigger>
                    <TabsTrigger value="tab3" attr:data-testid="tabs-trigger-3">"Tab Three"</TabsTrigger>
                </TabsList>
                <TabsContent value="tab1" attr:data-testid="tabs-content-1">
                    <p>"Content for tab one."</p>
                </TabsContent>
                <TabsContent value="tab2" attr:data-testid="tabs-content-2">
                    <p>"Content for tab two."</p>
                </TabsContent>
                <TabsContent value="tab3" attr:data-testid="tabs-content-3">
                    <p>"Content for tab three."</p>
                </TabsContent>
            </Tabs>

            // Vertical tabs for testing orientation
            <Tabs default_value="vtab1" orientation=TabsOrientation::Vertical>
                <TabsList attr:data-testid="vtabs-list">
                    <TabsTrigger value="vtab1" attr:data-testid="vtabs-trigger-1">"Vertical 1"</TabsTrigger>
                    <TabsTrigger value="vtab2" attr:data-testid="vtabs-trigger-2">"Vertical 2"</TabsTrigger>
                </TabsList>
                <TabsContent value="vtab1" attr:data-testid="vtabs-content-1">
                    <p>"Vertical content one."</p>
                </TabsContent>
                <TabsContent value="vtab2" attr:data-testid="vtabs-content-2">
                    <p>"Vertical content two."</p>
                </TabsContent>
            </Tabs>
        </div>
    }
}
