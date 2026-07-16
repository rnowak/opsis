use leptos::prelude::*;

use super::label::Label;

#[cfg(feature = "hydrate")]
use leptos::wasm_bindgen::JsCast;

// -- Control click relay --------------------------------------------------

/// Relay a click event to a `[role=checkbox]` or `[role=radio]` descendant
/// if the click didn't originate from the control itself.  Shared by `Field`
/// and `FieldLabel` so that clicking anywhere in the container toggles.
#[cfg(feature = "hydrate")]
fn relay_click_to_control(ev: &leptos::ev::MouseEvent) {
    use leptos::web_sys;

    let target = ev.target();
    let current = ev.current_target();

    // If the click already hit the control itself, do nothing.
    if let Some(t) = target.as_ref()
        && let Some(el) = t.dyn_ref::<web_sys::HtmlElement>()
    {
        let role = el.get_attribute("role");
        if matches!(role.as_deref(), Some("checkbox") | Some("radio")) {
            return;
        }
    }

    // Find the checkbox or radio descendant and click it.
    if let Some(ct) = current
        && let Some(container) = ct.dyn_ref::<web_sys::HtmlElement>()
        && let Ok(Some(cb)) = container.query_selector("[role=checkbox],[role=radio]")
        && let Some(cb_el) = cb.dyn_ref::<web_sys::HtmlElement>()
    {
        cb_el.click();
    }
}

// -- Orientation enum -----------------------------------------------------

#[derive(Default, Clone, Copy, PartialEq)]
pub enum FieldOrientation {
    #[default]
    Vertical,
    Horizontal,
    Responsive,
}

impl FieldOrientation {
    fn classes(&self) -> &'static str {
        match self {
            Self::Vertical => "flex-col [&>*]:w-full [&>.sr-only]:w-auto",
            Self::Horizontal => {
                "flex-row items-center \
                [&>[data-slot=field-label]]:flex-auto \
                has-[>[data-slot=field-content]]:items-start \
                has-[>[data-slot=field-content]]:[&>[role=checkbox],[role=radio]]:mt-px"
            }
            Self::Responsive => {
                "flex-col \
                @md/field-group:flex-row @md/field-group:items-center \
                [&>*]:w-full @md/field-group:[&>*]:w-auto [&>.sr-only]:w-auto \
                @md/field-group:[&>[data-slot=field-label]]:flex-auto \
                @md/field-group:has-[>[data-slot=field-content]]:items-start \
                @md/field-group:has-[>[data-slot=field-content]]:[&>[role=checkbox],[role=radio]]:mt-px"
            }
        }
    }

    fn data_value(&self) -> &'static str {
        match self {
            Self::Vertical => "vertical",
            Self::Horizontal => "horizontal",
            Self::Responsive => "responsive",
        }
    }
}

// -- FieldLegend variant --------------------------------------------------

#[derive(Default, Clone, Copy, PartialEq)]
pub enum FieldLegendVariant {
    #[default]
    Legend,
    Label,
}

impl FieldLegendVariant {
    fn data_value(&self) -> &'static str {
        match self {
            Self::Legend => "legend",
            Self::Label => "label",
        }
    }
}

// -- Class strings --------------------------------------------------------
// CN classes own: gap, text size, font, colors, checked/disabled states,
//   nested field border/rounded/padding, separator sizing.
// Inline Tailwind owns: layout flow, group markers, container queries,
//   overflow, leading, orientation-dependent layout, link styling.

const FIELD_SET_BASE: &str = "cn-field-set flex flex-col";

const FIELD_LEGEND_BASE: &str = "cn-field-legend";

const FIELD_GROUP_BASE: &str =
    "cn-field-group group/field-group @container/field-group flex w-full flex-col";

const FIELD_BASE: &str = "cn-field group/field flex w-full gap-3 \
    data-[invalid=true]:text-destructive \
    has-[[role=checkbox]]:cursor-pointer has-[[role=radio]]:cursor-pointer";

const FIELD_CONTENT_BASE: &str =
    "cn-field-content group/field-content flex flex-1 flex-col leading-snug";

const FIELD_LABEL_BASE: &str = "cn-field-label \
    group/field-label peer/field-label w-fit leading-snug \
    has-[>[data-slot=field]]:w-full has-[>[data-slot=field]]:flex-col";

const FIELD_TITLE_BASE: &str = "cn-field-title flex w-fit items-center leading-snug";

const FIELD_DESCRIPTION_BASE: &str = "cn-field-description leading-normal font-normal \
    group-has-[[data-orientation=horizontal]]/field:text-balance \
    last:mt-0 nth-last-2:-mt-1 \
    [&>a]:underline [&>a]:underline-offset-4 [&>a:hover]:text-primary";

const FIELD_SEPARATOR_BASE: &str = "cn-field-separator relative";

const FIELD_SEPARATOR_CONTENT_BASE: &str =
    "cn-field-separator-content relative mx-auto block w-fit bg-background";

const FIELD_ERROR_BASE: &str = "cn-field-error font-normal";

// -- Components -----------------------------------------------------------

/// Semantic `<fieldset>` container with spacing presets.
#[component]
pub fn FieldSet(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", FIELD_SET_BASE, class);

    view! {
        <fieldset data-slot="field-set" class=classes>
            {children()}
        </fieldset>
    }
}

/// Legend for a `FieldSet`. Use `variant=Label` for label-sized text.
#[component]
pub fn FieldLegend(
    #[prop(optional)] variant: FieldLegendVariant,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let classes = format!("{} {}", FIELD_LEGEND_BASE, class);

    view! {
        <legend data-slot="field-legend" data-variant=variant.data_value() class=classes>
            {children()}
        </legend>
    }
}

/// Layout wrapper that stacks `Field` components and enables container queries.
#[component]
pub fn FieldGroup(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", FIELD_GROUP_BASE, class);

    view! {
        <div data-slot="field-group" class=classes>
            {children()}
        </div>
    }
}

/// Core wrapper for a single field. Provides orientation and invalid state.
///
/// When the field contains a `[role=checkbox]` or `[role=radio]` descendant,
/// clicking anywhere in the container toggles the control.
#[component]
pub fn Field(
    #[prop(optional)] orientation: FieldOrientation,
    /// Set `true` to propagate disabled styling to children (label opacity, etc.).
    #[prop(optional)]
    data_disabled: bool,
    /// Set `true` to propagate invalid styling to children.
    #[prop(optional)]
    data_invalid: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let classes = format!("{} {} {}", FIELD_BASE, orientation.classes(), class);

    view! {
        <div
            role="group"
            data-slot="field"
            data-orientation=orientation.data_value()
            data-disabled=data_disabled.then_some("true")
            data-invalid=data_invalid.then_some("true")
            class=classes
            on:click=move |ev: leptos::ev::MouseEvent| {
                #[cfg(feature = "hydrate")]
                relay_click_to_control(&ev);
                let _ = ev;
            }
        >
            {children()}
        </div>
    }
}

/// Flex column that groups control and descriptions beside the label.
#[component]
pub fn FieldContent(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", FIELD_CONTENT_BASE, class);

    view! {
        <div data-slot="field-content" class=classes>
            {children()}
        </div>
    }
}

/// Renders a `Label` with field-label CN styles layered on top.
///
/// Pass `for_id` to associate with an input element via the `for` attribute.
///
/// When wrapping a `[role=checkbox]` or `[role=radio]` descendant (a
/// `<button>`, not a native `<input>`), the `<label>` element can't
/// auto-forward clicks. This component adds an `on:click` handler that
/// relays the click to the control button when the click originated outside it.
#[component]
pub fn FieldLabel(
    #[prop(optional, into)] for_id: String,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let classes = format!("{} {}", FIELD_LABEL_BASE, class);

    view! {
        <Label
            for_id=for_id
            class=classes
            on:click=move |ev: leptos::ev::MouseEvent| {
                #[cfg(feature = "hydrate")]
                relay_click_to_control(&ev);
                let _ = ev;
            }
        >
            {children()}
        </Label>
    }
}

/// Title with label styling inside `FieldContent`.
#[component]
pub fn FieldTitle(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", FIELD_TITLE_BASE, class);

    view! {
        <div data-slot="field-label" class=classes>
            {children()}
        </div>
    }
}

/// Helper text slot. Automatically balances in horizontal layouts.
#[component]
pub fn FieldDescription(
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let classes = format!("{} {}", FIELD_DESCRIPTION_BASE, class);

    view! {
        <p data-slot="field-description" class=classes>
            {children()}
        </p>
    }
}

/// Visual divider between sections inside a `FieldGroup`.
/// Accepts optional children for inline content (e.g., "Or continue with").
#[component]
pub fn FieldSeparator(
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let classes = format!("{} {}", FIELD_SEPARATOR_BASE, class);
    let has_content = children.is_some();

    view! {
        <div data-slot="field-separator" data-content=has_content class=classes>
            <div
                data-slot="separator"
                role="separator"
                aria-orientation="horizontal"
                data-orientation="horizontal"
                class="cn-separator cn-separator-horizontal absolute inset-0 top-1/2"
            />
            {children.map(|c| {
                view! {
                    <span data-slot="field-separator-content" class=FIELD_SEPARATOR_CONTENT_BASE>
                        {c()}
                    </span>
                }
            })}
        </div>
    }
}

/// Accessible error container for validation messages.
#[component]
pub fn FieldError(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let classes = format!("{} {}", FIELD_ERROR_BASE, class);

    view! {
        <div role="alert" data-slot="field-error" class=classes>
            {children()}
        </div>
    }
}
