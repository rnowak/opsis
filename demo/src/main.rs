mod demo;
mod test_routes;

use demo::DemoPage;
use leptos::prelude::*;
use leptos_opsis::theme::ThemeProvider;
use leptos_opsis::toast::Toaster;
use leptos_router::components::*;
use leptos_router::path;

fn main() {
    console_error_panic_hook::set_once();

    mount_to_body(|| {
        view! {
            <div data-ready="true">
                <ThemeProvider>
                    <Router>
                        <Routes fallback=|| "Not found">
                            <Route path=path!("/") view=DemoPage />
                            <Route path=path!("/test/dialog") view=test_routes::dialog::DialogTest />
                            <Route path=path!("/test/sheet") view=test_routes::sheet::SheetTest />
                            <Route path=path!("/test/dropdown") view=test_routes::dropdown::DropdownTest />
                            <Route path=path!("/test/command") view=test_routes::command::CommandTest />
                            <Route path=path!("/test/select") view=test_routes::select::SelectTest />
                            <Route path=path!("/test/floating-scroll") view=test_routes::floating_edges::FloatingScrollTest />
                            <Route path=path!("/test/navigation-guard") view=test_routes::navigation_guard::NavigationGuardTest />
                            <Route path=path!("/test/theme-toast") view=test_routes::theme_toast::ThemeToastTest />
                            <Route path=path!("/test/dropdown-keyboard") view=test_routes::dropdown::DropdownKeyboardTest />
                            <Route path=path!("/test/select-dynamic") view=test_routes::select::SelectDynamicTest />
                            <Route path=path!("/test/tabs") view=test_routes::tabs::TabsTest />
                            <Route path=path!("/test/tooltip") view=test_routes::tooltip::TooltipTest />
                            <Route path=path!("/test/popover") view=test_routes::popover::PopoverTest />
                            <Route path=path!("/test/radio-group") view=test_routes::radio_group::RadioGroupTest />
                            <Route path=path!("/test/collapsible") view=test_routes::collapsible::CollapsibleTest />
                            <Route path=path!("/test/switch") view=test_routes::switch::SwitchTest />
                            <Route path=path!("/test/checkbox") view=test_routes::checkbox::CheckboxTest />
                            <Route path=path!("/test/dismiss-stack") view=test_routes::dismiss_stack::DismissStackTest />
                            <Route path=path!("/test/scroll-into-view") view=test_routes::scroll_into_view::ScrollIntoViewTest />
                            <Route path=path!("/test/live-region") view=test_routes::live_region::LiveRegionTest />
                            <Route path=path!("/test/stacked-dialog") view=test_routes::stacked_dialog::StackedDialogTest />
                            <Route path=path!("/test/floating-edges") view=test_routes::floating_edges::FloatingEdgesTest />
                        </Routes>
                    </Router>
                    <Toaster />
                </ThemeProvider>
            </div>
        }
    });
}
