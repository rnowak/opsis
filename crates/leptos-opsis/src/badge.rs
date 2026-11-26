use leptos::prelude::*;

// -- Variant enum ---------------------------------------------------------

#[derive(Default, Clone, Copy, PartialEq)]
pub enum BadgeVariant {
    #[default]
    Default,
    Secondary,
    Destructive,
    Outline,
    Ghost,
    Link,
}

impl BadgeVariant {
    fn classes(&self) -> &'static str {
        match self {
            Self::Default => "cn-badge-variant-default",
            Self::Secondary => "cn-badge-variant-secondary",
            Self::Destructive => "cn-badge-variant-destructive",
            Self::Outline => "cn-badge-variant-outline",
            Self::Ghost => "cn-badge-variant-ghost",
            Self::Link => "cn-badge-variant-link",
        }
    }

    fn data_value(&self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Secondary => "secondary",
            Self::Destructive => "destructive",
            Self::Outline => "outline",
            Self::Ghost => "ghost",
            Self::Link => "link",
        }
    }
}

// -- Class strings (CN classes from style-nova.css) -----------------------

const BADGE_BASE: &str = "cn-badge group/badge";

// -- Component ------------------------------------------------------------

/// A small status descriptor.
///
/// Pass `href` to render as an `<a>` link — this activates the CN hover
/// styles that target `[a&]` (e.g. `[a&]:hover:bg-primary/90`).
#[component]
pub fn Badge(
    #[prop(optional)] variant: BadgeVariant,
    #[prop(optional, into)] href: Option<String>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let classes = format!("{} {} {}", BADGE_BASE, variant.classes(), class);

    if let Some(href) = href {
        view! {
            <a data-slot="badge" data-variant=variant.data_value() href=href class=classes>
                {children()}
            </a>
        }
        .into_any()
    } else {
        view! {
            <span data-slot="badge" data-variant=variant.data_value() class=classes>
                {children()}
            </span>
        }
        .into_any()
    }
}
