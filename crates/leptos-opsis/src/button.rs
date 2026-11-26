use leptos::prelude::*;

// -- Variant & Size enums ------------------------------------------------

/// Button variants — matches shadcn/ui exactly.
#[derive(Default, Clone, Copy, PartialEq)]
pub enum ButtonVariant {
    #[default]
    Default,
    Destructive,
    Outline,
    Secondary,
    Ghost,
    Link,
}

/// Button sizes — matches shadcn/ui exactly.
#[derive(Default, Clone, Copy, PartialEq)]
pub enum ButtonSize {
    Xs,
    Sm,
    #[default]
    Default,
    Lg,
    Icon,
    IconXs,
    IconSm,
    IconLg,
}

// -- CN class mappings (from style-nova.css) -------------------------------

pub const BUTTON_BASE: &str = "cn-button group/button";

impl ButtonVariant {
    pub fn classes(&self) -> &'static str {
        match self {
            Self::Default => "cn-button-variant-default",
            Self::Destructive => "cn-button-variant-destructive",
            Self::Outline => "cn-button-variant-outline",
            Self::Secondary => "cn-button-variant-secondary",
            Self::Ghost => "cn-button-variant-ghost",
            Self::Link => "cn-button-variant-link",
        }
    }

    pub fn data_value(&self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Destructive => "destructive",
            Self::Outline => "outline",
            Self::Secondary => "secondary",
            Self::Ghost => "ghost",
            Self::Link => "link",
        }
    }
}

impl ButtonSize {
    pub fn classes(&self) -> &'static str {
        match self {
            Self::Xs => "cn-button-size-xs",
            Self::Sm => "cn-button-size-sm",
            Self::Default => "cn-button-size-default",
            Self::Lg => "cn-button-size-lg",
            Self::Icon => "cn-button-size-icon",
            Self::IconXs => "cn-button-size-icon-xs",
            Self::IconSm => "cn-button-size-icon-sm",
            Self::IconLg => "cn-button-size-icon-lg",
        }
    }
}

// -- Component ------------------------------------------------------------

#[component]
pub fn Button(
    #[prop(optional)] variant: ButtonVariant,
    #[prop(optional)] size: ButtonSize,
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    children: Children,
) -> impl IntoView {
    let classes = format!(
        "{} {} {} {}",
        BUTTON_BASE,
        variant.classes(),
        size.classes(),
        class,
    );

    let variant_str = variant.data_value();
    let size_str = match size {
        ButtonSize::Xs => "xs",
        ButtonSize::Sm => "sm",
        ButtonSize::Default => "default",
        ButtonSize::Lg => "lg",
        ButtonSize::Icon => "icon",
        ButtonSize::IconXs => "icon-xs",
        ButtonSize::IconSm => "icon-sm",
        ButtonSize::IconLg => "icon-lg",
    };

    view! {
        <button
            class=classes
            disabled=move || disabled.get().unwrap_or(false)
            data-slot="button"
            data-variant=variant_str
            data-size=size_str
        >
            {children()}
        </button>
    }
}
