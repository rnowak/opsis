use leptos::prelude::*;

// -- Size enum ------------------------------------------------------------

#[derive(Default, Clone, Copy, PartialEq)]
pub enum AvatarSize {
    Sm,
    #[default]
    Default,
    Lg,
}

impl AvatarSize {
    fn data_value(&self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Default => "default",
            Self::Lg => "lg",
        }
    }
}

// -- Avatar (root) --------------------------------------------------------

const AVATAR_BASE: &str = "cn-avatar group/avatar isolate";

#[component]
pub fn Avatar(
    #[prop(optional)] size: AvatarSize,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let classes = format!("{} {}", AVATAR_BASE, class);

    view! {
        <span class=classes data-slot="avatar" data-size=size.data_value()>
            {children()}
        </span>
    }
}

// -- AvatarImage ----------------------------------------------------------

const AVATAR_IMAGE_BASE: &str = "cn-avatar-image relative z-10 object-cover";

#[component]
pub fn AvatarImage(
    #[prop(into)] src: String,
    #[prop(optional, into)] alt: String,
    #[prop(optional, into)] class: String,
    /// Signal that will be set to `true` when the image loads successfully.
    #[prop(optional, into)]
    on_load: Option<WriteSignal<bool>>,
    /// Signal that will be set to `true` when the image fails to load.
    #[prop(optional, into)]
    on_error: Option<WriteSignal<bool>>,
) -> impl IntoView {
    let classes = format!("{} {}", AVATAR_IMAGE_BASE, class);

    view! {
        <img
            class=classes
            data-slot="avatar-image"
            src=src
            alt=alt
            on:load=move |_| {
                if let Some(s) = on_load {
                    s.set(true);
                }
            }
            on:error=move |_| {
                if let Some(s) = on_error {
                    s.set(true);
                }
            }
        />
    }
}

// -- AvatarFallback -------------------------------------------------------

const AVATAR_FALLBACK_BASE: &str = "cn-avatar-fallback absolute inset-0";

#[component]
pub fn AvatarFallback(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", AVATAR_FALLBACK_BASE, class);

    view! {
        <span class=classes data-slot="avatar-fallback">
            {children()}
        </span>
    }
}

// -- AvatarBadge ----------------------------------------------------------

const AVATAR_BADGE_BASE: &str = "cn-avatar-badge \
    group-data-[size=sm]/avatar:size-2 group-data-[size=sm]/avatar:[&>svg]:hidden \
    group-data-[size=default]/avatar:size-2.5 group-data-[size=default]/avatar:[&>svg]:size-2 \
    group-data-[size=lg]/avatar:size-3 group-data-[size=lg]/avatar:[&>svg]:size-2";

#[component]
pub fn AvatarBadge(
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let classes = format!("{} {}", AVATAR_BADGE_BASE, class);

    view! {
        <span class=classes data-slot="avatar-badge">
            {children.map(|c| c())}
        </span>
    }
}

// -- AvatarGroup ----------------------------------------------------------

const AVATAR_GROUP_BASE: &str = "cn-avatar-group group/avatar-group";

#[component]
pub fn AvatarGroup(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", AVATAR_GROUP_BASE, class);

    view! {
        <div class=classes data-slot="avatar-group">
            {children()}
        </div>
    }
}

// -- AvatarGroupCount -----------------------------------------------------

const AVATAR_GROUP_COUNT_BASE: &str = "cn-avatar-group-count";

#[component]
pub fn AvatarGroupCount(
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let classes = format!("{} {}", AVATAR_GROUP_COUNT_BASE, class);

    view! {
        <div class=classes data-slot="avatar-group-count">
            {children()}
        </div>
    }
}
