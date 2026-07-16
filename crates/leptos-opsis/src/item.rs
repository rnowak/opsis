use leptos::prelude::*;

// -- Variant enums --------------------------------------------------------

#[derive(Default, Clone, Copy, PartialEq)]
pub enum ItemVariant {
    #[default]
    Default,
    Outline,
    Muted,
}

impl ItemVariant {
    fn classes(&self) -> &'static str {
        match self {
            Self::Default => "cn-item-variant-default",
            Self::Outline => "cn-item-variant-outline",
            Self::Muted => "cn-item-variant-muted",
        }
    }

    fn data_value(&self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Outline => "outline",
            Self::Muted => "muted",
        }
    }
}

#[derive(Default, Clone, Copy, PartialEq)]
pub enum ItemSize {
    #[default]
    Default,
    Sm,
    Xs,
}

impl ItemSize {
    fn classes(&self) -> &'static str {
        match self {
            Self::Default => "cn-item-size-default",
            Self::Sm => "cn-item-size-sm",
            Self::Xs => "cn-item-size-xs",
        }
    }

    fn data_value(&self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
            Self::Xs => "xs",
        }
    }
}

#[derive(Default, Clone, Copy, PartialEq)]
pub enum ItemMediaVariant {
    #[default]
    Default,
    Icon,
    Image,
}

impl ItemMediaVariant {
    fn classes(&self) -> &'static str {
        match self {
            Self::Default => "cn-item-media-variant-default",
            Self::Icon => "cn-item-media-variant-icon",
            Self::Image => "cn-item-media-variant-image",
        }
    }

    fn data_value(&self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Icon => "icon",
            Self::Image => "image",
        }
    }
}

// -- Class strings --------------------------------------------------------
// CN classes own: appearance, theming-coupled sizing (gap, padding, border,
//   rounded, text-sm, font, transitions, svg sizing, responsive size tweaks).
// Inline Tailwind owns: layout flow, overflow, accessibility states,
//   element behavior.

// Inline utilities are stripped to ONLY the CN class hook + Tailwind variant
// markers (group/item). All appearance properties come from the CN class in
// defaults.css / vendored styles so that variant CN classes can override them
// (both live in @layer base; inline utilities would be in @layer utilities and
// always win, breaking variant overrides like cn-item-variant-outline).

const ITEM_BASE: &str = "cn-item group/item";

const ITEM_MEDIA_BASE: &str = "cn-item-media";

const ITEM_CONTENT_BASE: &str = "cn-item-content";

const ITEM_TITLE_BASE: &str = "cn-item-title";

const ITEM_DESCRIPTION_BASE: &str = "cn-item-description";

const ITEM_ACTIONS_BASE: &str = "cn-item-actions";

const ITEM_HEADER_BASE: &str = "cn-item-header";

const ITEM_FOOTER_BASE: &str = "cn-item-footer";

const ITEM_GROUP_BASE: &str = "cn-item-group group/item-group";

const ITEM_SEPARATOR_BASE: &str = "cn-item-separator";

// -- Components -----------------------------------------------------------

#[component]
pub fn Item(
    #[prop(optional)] variant: ItemVariant,
    #[prop(optional)] size: ItemSize,
    /// When set, renders as an `<a>` element instead of a `<div>`.
    #[prop(optional, into)]
    href: String,
    /// Link target (e.g. `"_blank"`). Only used when `href` is set.
    #[prop(optional, into)]
    target: String,
    /// Link rel (e.g. `"noopener noreferrer"`). Only used when `href` is set.
    #[prop(optional, into)]
    rel: String,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let classes = format!(
        "{} {} {} {}",
        ITEM_BASE,
        variant.classes(),
        size.classes(),
        class,
    );

    let is_link = !href.is_empty();
    let target_attr = if target.is_empty() {
        None
    } else {
        Some(target)
    };
    let rel_attr = if rel.is_empty() { None } else { Some(rel) };

    if is_link {
        view! {
            <a
                data-slot="item"
                data-variant=variant.data_value()
                data-size=size.data_value()
                role="listitem"
                href=href
                target=target_attr
                rel=rel_attr
                class=classes
            >
                {children()}
            </a>
        }
        .into_any()
    } else {
        view! {
            <div
                data-slot="item"
                data-variant=variant.data_value()
                data-size=size.data_value()
                role="listitem"
                class=classes
            >
                {children()}
            </div>
        }
        .into_any()
    }
}

#[component]
pub fn ItemMedia(
    #[prop(optional)] variant: ItemMediaVariant,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let classes = format!("{} {} {}", ITEM_MEDIA_BASE, variant.classes(), class);

    view! {
        <div data-slot="item-media" data-variant=variant.data_value() class=classes>
            {children()}
        </div>
    }
}

#[component]
pub fn ItemContent(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", ITEM_CONTENT_BASE, class);

    view! {
        <div data-slot="item-content" class=classes>
            {children()}
        </div>
    }
}

#[component]
pub fn ItemTitle(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", ITEM_TITLE_BASE, class);

    view! {
        <div data-slot="item-title" class=classes>
            {children()}
        </div>
    }
}

#[component]
pub fn ItemDescription(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", ITEM_DESCRIPTION_BASE, class);

    view! {
        <p data-slot="item-description" class=classes>
            {children()}
        </p>
    }
}

#[component]
pub fn ItemActions(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", ITEM_ACTIONS_BASE, class);

    view! {
        <div data-slot="item-actions" class=classes>
            {children()}
        </div>
    }
}

#[component]
pub fn ItemHeader(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", ITEM_HEADER_BASE, class);

    view! {
        <div data-slot="item-header" class=classes>
            {children()}
        </div>
    }
}

#[component]
pub fn ItemFooter(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", ITEM_FOOTER_BASE, class);

    view! {
        <div data-slot="item-footer" class=classes>
            {children()}
        </div>
    }
}

#[component]
pub fn ItemGroup(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", ITEM_GROUP_BASE, class);

    view! {
        <div data-slot="item-group" role="list" class=classes>
            {children()}
        </div>
    }
}

/// Renders a horizontal separator between items.
/// Uses our existing Separator component internally with CN override.
#[component]
pub fn ItemSeparator(#[prop(optional, into)] class: String) -> impl IntoView {
    let classes = format!("{} {}", ITEM_SEPARATOR_BASE, class);

    view! {
        <div
            data-slot="item-separator"
            role="separator"
            aria-orientation="horizontal"
            data-orientation="horizontal"
            class=format!("cn-separator cn-separator-horizontal {}", classes)
        />
    }
}
