use leptos::prelude::*;

// -- Orientation enum -----------------------------------------------------

#[derive(Default, Clone, Copy, PartialEq)]
pub enum SeparatorOrientation {
    #[default]
    Horizontal,
    Vertical,
}

impl SeparatorOrientation {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }
}

// -- Class strings (CN classes from style-nova.css) ------------------------

const SEPARATOR_BASE: &str = "cn-separator";

impl SeparatorOrientation {
    fn cn_class(&self) -> &'static str {
        match self {
            Self::Horizontal => "cn-separator-horizontal",
            Self::Vertical => "cn-separator-vertical",
        }
    }
}

// -- Component ------------------------------------------------------------

#[component]
pub fn Separator(
    #[prop(optional)] orientation: SeparatorOrientation,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let classes = format!("{} {} {}", SEPARATOR_BASE, orientation.cn_class(), class);

    view! {
        <div
            data-slot="separator"
            role="separator"
            aria-orientation=orientation.as_str()
            data-orientation=orientation.as_str()
            class=classes
        />
    }
}
