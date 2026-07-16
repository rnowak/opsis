use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys;

use super::button::{BUTTON_BASE, ButtonVariant};
use super::input::INPUT_BASE;

// ==========================================================================
// InputGroup
// ==========================================================================

// CN .cn-input-group covers: border, colors, focus/error ring, disabled bg,
//   h-8, rounded-lg, transition-colors, alignment cascading, combobox nesting.
// Inline covers: group scope, positioning, flex layout, width, min-w,
//   outline, textarea auto-height.

const INPUT_GROUP_BASE: &str = "cn-input-group group/input-group \
    relative flex w-full items-center min-w-0 outline-none \
    has-[>textarea]:h-auto";

/// Wrapper for inputs and addons.
#[component]
pub fn InputGroup(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{INPUT_GROUP_BASE} {class}");

    view! {
        <div data-slot="input-group" role="group" class=classes>
            {children()}
        </div>
    }
}

// ==========================================================================
// InputGroupAddon
// ==========================================================================

/// Alignment of the addon relative to the input.
#[derive(Default, Clone, Copy, PartialEq)]
pub enum InputGroupAddonAlign {
    #[default]
    InlineStart,
    InlineEnd,
    BlockStart,
    BlockEnd,
}

impl InputGroupAddonAlign {
    /// Returns the CN align class + structural ordering classes.
    pub fn classes(&self) -> &'static str {
        match self {
            Self::InlineStart => "cn-input-group-addon-align-inline-start order-first",
            Self::InlineEnd => "cn-input-group-addon-align-inline-end order-last",
            Self::BlockStart => {
                "cn-input-group-addon-align-block-start order-first w-full justify-start"
            }
            Self::BlockEnd => {
                "cn-input-group-addon-align-block-end order-last w-full justify-start"
            }
        }
    }

    pub fn data_value(&self) -> &'static str {
        match self {
            Self::InlineStart => "inline-start",
            Self::InlineEnd => "inline-end",
            Self::BlockStart => "block-start",
            Self::BlockEnd => "block-end",
        }
    }
}

// CN .cn-input-group-addon covers: text color, h-auto, gap, py, font,
//   disabled opacity, kbd border-radius, svg sizing.
// Inline covers: flex layout, cursor-text, select-none.

const INPUT_GROUP_ADDON_BASE: &str = "cn-input-group-addon \
    flex cursor-text items-center justify-center select-none";

/// Displays icons, text, buttons, or other content alongside inputs.
///
/// For proper focus navigation, place `InputGroupAddon` after `InputGroupInput`
/// in the DOM. Use the `align` prop to visually position the addon.
#[component]
pub fn InputGroupAddon(
    #[prop(optional)] align: InputGroupAddonAlign,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let classes = format!("{INPUT_GROUP_ADDON_BASE} {} {class}", align.classes());

    view! {
        <div
            role="group"
            data-slot="input-group-addon"
            data-align=align.data_value()
            class=classes
            on:click=move |ev: web_sys::MouseEvent| {
                // Don't steal focus from buttons within the addon
                if let Some(target) = ev.target()
                    && let Some(el) = target.dyn_ref::<web_sys::Element>()
                    && el.closest("button").ok().flatten().is_some() {
                        return;
                }
                // Focus the input/textarea in the input group
                if let Some(current) = ev.current_target()
                    && let Some(el) = current.dyn_ref::<web_sys::HtmlElement>()
                    && let Some(parent) = el.parent_element()
                    && let Ok(Some(control)) = parent.query_selector("[data-slot=input-group-control], input[data-slot=input]",) {
                        let _ = control.unchecked_ref::<web_sys::HtmlElement>().focus();
                }
            }
        >
            {children()}
        </div>
    }
}

// ==========================================================================
// InputGroupButton
// ==========================================================================

/// Size variants for InputGroupButton.
#[derive(Default, Clone, Copy, PartialEq)]
pub enum InputGroupButtonSize {
    #[default]
    Xs,
    /// No Nova CN class — uses upstream classes inline.
    Sm,
    IconXs,
    IconSm,
}

impl InputGroupButtonSize {
    pub fn classes(&self) -> &'static str {
        match self {
            Self::Xs => "cn-input-group-button-size-xs",
            Self::Sm => "h-8 gap-1.5 rounded-md px-2.5 has-[>svg]:px-2.5",
            Self::IconXs => "cn-input-group-button-size-icon-xs",
            Self::IconSm => "cn-input-group-button-size-icon-sm",
        }
    }

    pub fn data_value(&self) -> &'static str {
        match self {
            Self::Xs => "xs",
            Self::Sm => "sm",
            Self::IconXs => "icon-xs",
            Self::IconSm => "icon-sm",
        }
    }
}

// CN .cn-input-group-button covers: gap, text-sm.
// Inline covers: flex, items-center, shadow-none.

const INPUT_GROUP_BUTTON_BASE: &str = "cn-input-group-button flex items-center shadow-none";

/// Styled button for use within `InputGroupAddon`.
///
/// Defaults to `variant: Ghost` and `size: Xs`.
#[component]
pub fn InputGroupButton(
    #[prop(optional)] size: InputGroupButtonSize,
    #[prop(optional, default = ButtonVariant::Ghost)] variant: ButtonVariant,
    #[prop(optional)] disabled: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let classes = format!(
        "{BUTTON_BASE} {} {INPUT_GROUP_BUTTON_BASE} {} {class}",
        variant.classes(),
        size.classes(),
    );

    view! {
        <button
            type="button"
            data-slot="button"
            data-variant=variant.data_value()
            data-size=size.data_value()
            class=classes
            disabled=disabled
        >
            {children()}
        </button>
    }
}

// ==========================================================================
// InputGroupText
// ==========================================================================

// CN .cn-input-group-text covers: text color, gap, text-sm, svg sizing.
// Inline covers: flex, items-center, svg pointer-events.

const INPUT_GROUP_TEXT_BASE: &str = "cn-input-group-text flex items-center \
    [&_svg]:pointer-events-none";

/// Text or icon content within an input group addon.
#[component]
pub fn InputGroupText(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{INPUT_GROUP_TEXT_BASE} {class}");

    view! {
        <span class=classes>
            {children()}
        </span>
    }
}

// ==========================================================================
// InputGroupInput
// ==========================================================================

// CN .cn-input-group-input covers: rounded-none, border-0, bg-transparent,
//   shadow-none, ring-0, focus-visible:ring-0, disabled:bg-transparent,
//   aria-invalid:ring-0, dark variants.
// Inline covers: flex-1 (layout).

const INPUT_GROUP_INPUT_OVERRIDE: &str = "cn-input-group-input flex-1";

/// Replacement for `Input` when building input groups.
///
/// Has input group styles pre-applied with `data-slot="input-group-control"`
/// for focus state handling.
#[component]
pub fn InputGroupInput(
    #[prop(optional, into)] r#type: String,
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] placeholder: String,
    #[prop(optional)] disabled: bool,
    #[prop(optional)] required: bool,
    #[prop(optional, into)] name: String,
    #[prop(optional, into)] id: String,
    #[prop(optional)] aria_invalid: bool,
    #[prop(optional)] node_ref: NodeRef<html::Input>,
) -> impl IntoView {
    let type_attr = if r#type.is_empty() {
        None
    } else {
        Some(r#type)
    };
    let classes = format!("{INPUT_BASE} {INPUT_GROUP_INPUT_OVERRIDE} {class}");
    let name_attr = if name.is_empty() { None } else { Some(name) };
    let id_attr = if id.is_empty() { None } else { Some(id) };

    view! {
        <input
            type=type_attr
            data-slot="input-group-control"
            class=classes
            placeholder=placeholder
            disabled=disabled
            required=required
            name=name_attr
            id=id_attr
            aria-invalid=aria_invalid.then_some("true")
            node_ref=node_ref
        />
    }
}

// ==========================================================================
// InputGroupTextarea
// ==========================================================================

// Textarea base classes (matching upstream textarea.tsx).
// CN .cn-textarea covers: border, colors, focus/error ring, disabled bg,
//   rounded-lg, bg-transparent, px-2.5, py-2, text-base, transition-colors,
//   md:text-sm.
// Inline covers: flex, field-sizing, min-height, width, outline,
//   placeholder color, disabled cursor.

const TEXTAREA_BASE: &str = "cn-textarea flex field-sizing-content min-h-16 w-full \
    outline-none placeholder:text-muted-foreground disabled:cursor-not-allowed";

// CN .cn-input-group-textarea covers: rounded-none, border-0, bg-transparent,
//   shadow-none, ring-0, focus-visible:ring-0, disabled bg, dark variants.
// Inline covers: flex-1, resize-none.

const INPUT_GROUP_TEXTAREA_OVERRIDE: &str = "cn-input-group-textarea flex-1 resize-none";

/// Replacement for `Textarea` when building input groups.
///
/// Has textarea group styles pre-applied with `data-slot="input-group-control"`
/// for focus state handling.
#[component]
pub fn InputGroupTextarea(
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] placeholder: String,
    #[prop(optional)] disabled: bool,
    #[prop(optional)] required: bool,
    #[prop(optional, into)] name: String,
    #[prop(optional, into)] id: String,
    #[prop(optional)] aria_invalid: bool,
    #[prop(optional)] node_ref: NodeRef<html::Textarea>,
) -> impl IntoView {
    let classes = format!("{TEXTAREA_BASE} {INPUT_GROUP_TEXTAREA_OVERRIDE} {class}");
    let name_attr = if name.is_empty() { None } else { Some(name) };
    let id_attr = if id.is_empty() { None } else { Some(id) };

    view! {
        <textarea
            data-slot="input-group-control"
            class=classes
            placeholder=placeholder
            disabled=disabled
            required=required
            name=name_attr
            id=id_attr
            aria-invalid=aria_invalid.then_some("true")
            node_ref=node_ref
        />
    }
}
