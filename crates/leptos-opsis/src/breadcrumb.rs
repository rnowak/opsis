use leptos::prelude::*;

// -- Class strings (CN classes from style-nova.css) -----------------------

const BREADCRUMB_LIST_BASE: &str =
    "cn-breadcrumb-list flex flex-wrap items-center break-words sm:gap-2.5";

const BREADCRUMB_ITEM_BASE: &str = "cn-breadcrumb-item inline-flex items-center";

const BREADCRUMB_LINK_BASE: &str = "cn-breadcrumb-link";

const BREADCRUMB_PAGE_BASE: &str = "cn-breadcrumb-page";

const BREADCRUMB_SEPARATOR_BASE: &str = "cn-breadcrumb-separator";

const BREADCRUMB_ELLIPSIS_BASE: &str = "cn-breadcrumb-ellipsis flex items-center justify-center";

// -- Components -----------------------------------------------------------

/// Root `<nav>` wrapper for a breadcrumb trail.
#[component]
pub fn Breadcrumb(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <nav aria-label="breadcrumb" data-slot="breadcrumb" class=class>
            {children()}
        </nav>
    }
}

/// Ordered list that contains breadcrumb items.
#[component]
pub fn BreadcrumbList(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", BREADCRUMB_LIST_BASE, class);

    view! {
        <ol data-slot="breadcrumb-list" class=classes>
            {children()}
        </ol>
    }
}

/// A single `<li>` in the breadcrumb trail.
#[component]
pub fn BreadcrumbItem(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", BREADCRUMB_ITEM_BASE, class);

    view! {
        <li data-slot="breadcrumb-item" class=classes>
            {children()}
        </li>
    }
}

/// An anchor link within a breadcrumb item.
#[component]
pub fn BreadcrumbLink(
    #[prop(into)] href: String,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let classes = format!("{} {}", BREADCRUMB_LINK_BASE, class);

    view! {
        <a data-slot="breadcrumb-link" href=href class=classes>
            {children()}
        </a>
    }
}

/// The current (active) page in the breadcrumb, rendered as non-interactive text.
#[component]
pub fn BreadcrumbPage(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", BREADCRUMB_PAGE_BASE, class);

    view! {
        <span
            data-slot="breadcrumb-page"
            role="link"
            aria-disabled="true"
            aria-current="page"
            class=classes
        >
            {children()}
        </span>
    }
}

/// Separator between breadcrumb items. Defaults to a chevron-right icon.
/// Pass children to use a custom separator.
#[component]
pub fn BreadcrumbSeparator(
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let classes = format!("{} {}", BREADCRUMB_SEPARATOR_BASE, class);

    let separator = children.map(|c| c()).unwrap_or_else(|| {
        view! {
            <svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m9 18 6-6-6-6"/></svg>
        }
        .into_any()
    });

    view! {
        <li
            data-slot="breadcrumb-separator"
            role="presentation"
            aria-hidden="true"
            class=classes
        >
            {separator}
        </li>
    }
}

/// Ellipsis indicator for collapsed breadcrumb items.
#[component]
pub fn BreadcrumbEllipsis(#[prop(optional, into)] class: String) -> impl IntoView {
    let classes = format!("{} {}", BREADCRUMB_ELLIPSIS_BASE, class);

    view! {
        <span
            data-slot="breadcrumb-ellipsis"
            role="presentation"
            aria-hidden="true"
            class=classes
        >
            <svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="1"/><circle cx="19" cy="12" r="1"/><circle cx="5" cy="12" r="1"/></svg>
            <span class="sr-only">"More"</span>
        </span>
    }
}
