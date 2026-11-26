use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::dropdown_menu::*;
use crate::icons::{CheckIcon, MoonIcon, PaletteIcon, SunIcon};
use leptos::prelude::*;

use super::{Theme, ThemeState};

/// Mode picker: a ghost icon button opening a Light / Dark / System menu.
///
/// Sun and moon are stacked and cross-fade via `dark:` classes (as on the
/// shadcn site). The current mode is shown with a check mark.
#[component]
pub fn ModeToggle() -> impl IntoView {
    let state = expect_context::<ThemeState>();

    view! {
        <DropdownMenu>
            <DropdownMenuTrigger>
                <Button variant=ButtonVariant::Ghost size=ButtonSize::Icon>
                    <SunIcon class="size-[1.2rem] rotate-0 scale-100 transition-transform dark:-rotate-90 dark:scale-0"/>
                    <MoonIcon class="absolute size-[1.2rem] rotate-90 scale-0 transition-transform dark:rotate-0 dark:scale-100"/>
                    <span class="sr-only">"Toggle theme"</span>
                </Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent align=ContentAlign::End>
                {[Theme::Light, Theme::Dark, Theme::System]
                    .into_iter()
                    .map(|t| {
                        let active = Signal::derive(move || state.theme.get() == t);
                        view! {
                            <DropdownMenuItem on:click=move |_| state.set(t)>
                                <ActiveCheck active/>
                                {t.as_str_label()}
                            </DropdownMenuItem>
                        }
                    })
                    .collect::<Vec<_>>()}
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

/// Dropdown containing mode (light/dark), base color, and accent color pickers.
#[component]
pub fn ThemeCustomizer() -> impl IntoView {
    let state = expect_context::<ThemeState>();

    view! {
        <DropdownMenu>
            <DropdownMenuTrigger>
                <Button variant=ButtonVariant::Outline>
                    <PaletteIcon class="size-4"/>
                    "Theme"
                </Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent align=ContentAlign::End class="w-48 p-0">
              <div class="max-h-[min(70vh,28rem)] overflow-y-auto overscroll-contain p-1">
                // ── Mode ────────────────────────────
                <DropdownMenuLabel>"Mode"</DropdownMenuLabel>
                {[Theme::Light, Theme::Dark, Theme::System]
                    .into_iter()
                    .map(|t| {
                        let active = Signal::derive(move || state.theme.get() == t);
                        view! {
                            <DropdownMenuItem keep_open=true on:click=move |_| state.set(t)>
                                <ActiveCheck active/>
                                {t.as_str_label()}
                            </DropdownMenuItem>
                        }
                    })
                    .collect::<Vec<_>>()}

                <DropdownMenuSeparator/>

                // ── Base Color ──────────────────────
                <DropdownMenuLabel>"Base Color"</DropdownMenuLabel>
                {state.all_base_colors.with_value(|colors| {
                    colors
                        .iter()
                        .map(|&bc| {
                            let active = Signal::derive(move || state.base_color.get() == bc);
                            view! {
                                <DropdownMenuItem keep_open=true on:click=move |_| state.set_base(bc)>
                                    <ActiveCheck active/>
                                    {bc.label()}
                                </DropdownMenuItem>
                            }
                        })
                        .collect::<Vec<_>>()
                })}

                <DropdownMenuSeparator/>

                // ── Accent Color ────────────────────
                <DropdownMenuLabel>"Accent Color"</DropdownMenuLabel>
                {state.all_accent_colors.with_value(|colors| {
                    colors
                        .iter()
                        .map(|&ac| {
                            let active = Signal::derive(move || state.accent_color.get() == ac);
                            view! {
                                <DropdownMenuItem keep_open=true on:click=move |_| state.set_accent(ac)>
                                    <ActiveCheck active/>
                                    {ac.label()}
                                </DropdownMenuItem>
                            }
                        })
                        .collect::<Vec<_>>()
                })}

                <DropdownMenuSeparator/>

                // ── Style ───────────────────────────
                <DropdownMenuLabel>"Style"</DropdownMenuLabel>
                {state.all_styles.with_value(|styles| {
                    styles
                        .iter()
                        .map(|&s| {
                            let active = Signal::derive(move || state.ui_style.get() == s);
                            view! {
                                <DropdownMenuItem keep_open=true on:click=move |_| state.set_style(s)>
                                    <ActiveCheck active/>
                                    {s.label()}
                                </DropdownMenuItem>
                            }
                        })
                        .collect::<Vec<_>>()
                })}
              </div>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

/// Check mark, visible when `active` is true.
#[component]
fn ActiveCheck(active: Signal<bool>) -> impl IntoView {
    view! {
        <CheckIcon
            class="size-4"
            class:opacity-0=move || !active.get()
        />
    }
}
