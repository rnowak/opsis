use leptos::prelude::*;

// -- Card (root) ----------------------------------------------------------

const CARD_BASE: &str = "cn-card group/card";

#[component]
pub fn Card(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", CARD_BASE, class);
    view! { <div data-slot="card" class=classes>{children()}</div> }
}

// -- CardHeader -----------------------------------------------------------

const CARD_HEADER_BASE: &str = "cn-card-header group/card-header";

#[component]
pub fn CardHeader(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", CARD_HEADER_BASE, class);
    view! { <div data-slot="card-header" class=classes>{children()}</div> }
}

// -- CardTitle ------------------------------------------------------------

const CARD_TITLE_BASE: &str = "cn-card-title cn-font-heading";

#[component]
pub fn CardTitle(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", CARD_TITLE_BASE, class);
    view! { <div data-slot="card-title" class=classes>{children()}</div> }
}

// -- CardDescription ------------------------------------------------------

const CARD_DESCRIPTION_BASE: &str = "cn-card-description";

#[component]
pub fn CardDescription(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", CARD_DESCRIPTION_BASE, class);
    view! { <div data-slot="card-description" class=classes>{children()}</div> }
}

// -- CardAction -----------------------------------------------------------

const CARD_ACTION_BASE: &str = "cn-card-action";

#[component]
pub fn CardAction(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", CARD_ACTION_BASE, class);
    view! { <div data-slot="card-action" class=classes>{children()}</div> }
}

// -- CardContent ----------------------------------------------------------

const CARD_CONTENT_BASE: &str = "cn-card-content";

#[component]
pub fn CardContent(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", CARD_CONTENT_BASE, class);
    view! { <div data-slot="card-content" class=classes>{children()}</div> }
}

// -- CardFooter -----------------------------------------------------------

const CARD_FOOTER_BASE: &str = "cn-card-footer";

#[component]
pub fn CardFooter(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", CARD_FOOTER_BASE, class);
    view! { <div data-slot="card-footer" class=classes>{children()}</div> }
}
