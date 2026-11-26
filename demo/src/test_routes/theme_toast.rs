use leptos::prelude::*;
use leptos_opsis::theme::ModeToggle;
use leptos_opsis::toast::{toast, toast_error};

#[component]
pub fn ThemeToastTest() -> impl IntoView {
    view! {
        <div class="p-8 space-y-4" data-testid="theme-toast-page">
            <ModeToggle />
            <button data-testid="toast-info" on:click=move |_| toast("Saved")>"Info"</button>
            <button data-testid="toast-error" on:click=move |_| toast_error("Failed")>"Error"</button>
        </div>
    }
}
