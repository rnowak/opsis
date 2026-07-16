use leptos::prelude::*;

use crate::separator::{Separator, SeparatorOrientation};

// -- Orientation enum -----------------------------------------------------

#[derive(Default, Clone, Copy, PartialEq)]
pub enum ButtonGroupOrientation {
    #[default]
    Horizontal,
    Vertical,
}

impl ButtonGroupOrientation {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }

    fn classes(&self) -> &'static str {
        match self {
            Self::Horizontal => {
                "cn-button-group-orientation-horizontal \
                [&>*:not(:first-child)]:rounded-l-none \
                [&>*:not(:first-child)]:border-l-0 \
                [&>*:not(:last-child)]:rounded-r-none \
                [&>[data-slot=dropdown-menu]:not(:first-child)>[data-slot=dropdown-menu-trigger]>[data-slot=button]]:rounded-l-none \
                [&>[data-slot=dropdown-menu]:not(:first-child)>[data-slot=dropdown-menu-trigger]>[data-slot=button]]:border-l-0 \
                [&>[data-slot=dropdown-menu]:not(:last-child)>[data-slot=dropdown-menu-trigger]>[data-slot=button]]:rounded-r-none"
            }
            Self::Vertical => {
                "cn-button-group-orientation-vertical \
                flex-col \
                [&>*:not(:first-child)]:rounded-t-none \
                [&>*:not(:first-child)]:border-t-0 \
                [&>*:not(:last-child)]:rounded-b-none \
                [&>[data-slot=dropdown-menu]:not(:first-child)>[data-slot=dropdown-menu-trigger]>[data-slot=button]]:rounded-t-none \
                [&>[data-slot=dropdown-menu]:not(:first-child)>[data-slot=dropdown-menu-trigger]>[data-slot=button]]:border-t-0 \
                [&>[data-slot=dropdown-menu]:not(:last-child)>[data-slot=dropdown-menu-trigger]>[data-slot=button]]:rounded-b-none"
            }
        }
    }
}

// -- Class strings (from shadcn/ui button-group.tsx) -----------------------

const BUTTON_GROUP_BASE: &str = "cn-button-group flex w-fit items-stretch \
    [&>*]:focus-visible:relative [&>*]:focus-visible:z-10 \
    [&>input]:flex-1";

const BUTTON_GROUP_TEXT_BASE: &str = "cn-button-group-text flex items-center shadow-xs \
    [&_svg]:pointer-events-none";

const BUTTON_GROUP_SEPARATOR_BASE: &str = "cn-button-group-separator relative m-0! self-stretch \
    data-[orientation=vertical]:h-auto";

// -- Components -----------------------------------------------------------

#[component]
pub fn ButtonGroup(
    #[prop(optional)] orientation: ButtonGroupOrientation,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let classes = format!("{} {} {}", BUTTON_GROUP_BASE, orientation.classes(), class,);

    view! {
        <div
            role="group"
            data-slot="button-group"
            data-orientation=orientation.as_str()
            class=classes
        >
            {children()}
        </div>
    }
}

#[component]
pub fn ButtonGroupText(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", BUTTON_GROUP_TEXT_BASE, class);

    view! {
        <div class=classes>
            {children()}
        </div>
    }
}

#[component]
pub fn ButtonGroupSeparator(
    #[prop(default = SeparatorOrientation::Vertical)] orientation: SeparatorOrientation,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let classes = format!("{} {}", BUTTON_GROUP_SEPARATOR_BASE, class);

    view! {
        <Separator orientation=orientation class=classes />
    }
}
