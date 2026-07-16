use crate::dropdown_menu::*;
use leptos::prelude::*;

use super::{Theme, ThemeState};

/// A theme toggle button with animated sun/moon icon swap.
///
/// Matches the shadcn site: sun and moon are stacked and cross-fade via
/// `dark:` classes with rotate + scale transitions. Toggles Light ↔ Dark.
#[component]
pub fn ModeToggle() -> impl IntoView {
    let state = expect_context::<ThemeState>();

    let toggle = move |_| {
        let next = match state.theme.get() {
            Theme::Dark => Theme::Light,
            _ => Theme::Dark,
        };
        state.set(next);
    };

    let label = move || match state.theme.get() {
        Theme::Light => "Light",
        Theme::Dark => "Dark",
        Theme::System => "System",
    };

    view! {
        <button
            class="inline-flex items-center justify-center gap-2 whitespace-nowrap rounded-md text-sm font-medium focus-visible:outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50 disabled:pointer-events-none disabled:opacity-50 hover:bg-accent hover:text-accent-foreground size-9"
            on:click=toggle
            title=label
        >
            // Sun — visible in light, rotates out in dark
            <svg
                xmlns="http://www.w3.org/2000/svg"
                width="16" height="16"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                stroke-width="2"
                stroke-linecap="round"
                stroke-linejoin="round"
                class="h-[1.2rem] w-[1.2rem] rotate-0 scale-100 transition-transform dark:-rotate-90 dark:scale-0"
            >
                <circle cx="12" cy="12" r="4"/>
                <path d="M12 2v2"/>
                <path d="M12 20v2"/>
                <path d="m4.93 4.93 1.41 1.41"/>
                <path d="m17.66 17.66 1.41 1.41"/>
                <path d="M2 12h2"/>
                <path d="M20 12h2"/>
                <path d="m6.34 17.66-1.41 1.41"/>
                <path d="m19.07 4.93-1.41 1.41"/>
            </svg>
            // Moon — hidden in light, rotates in for dark
            <svg
                xmlns="http://www.w3.org/2000/svg"
                width="16" height="16"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                stroke-width="2"
                stroke-linecap="round"
                stroke-linejoin="round"
                class="absolute h-[1.2rem] w-[1.2rem] rotate-90 scale-0 transition-transform dark:rotate-0 dark:scale-100"
            >
                <path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"/>
            </svg>
            <span class="sr-only">{label}</span>
        </button>
    }
}

/// Dropdown containing mode (light/dark), base color, and accent color pickers.
#[component]
pub fn ThemeCustomizer() -> impl IntoView {
    let state = expect_context::<ThemeState>();

    view! {
        <DropdownMenu>
            <DropdownMenuTrigger>
                <button
                    class="inline-flex items-center justify-center gap-2 whitespace-nowrap rounded-md text-sm font-medium focus-visible:outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50 border border-input hover:bg-accent hover:text-accent-foreground h-9 px-3"
                >
                    // Palette icon
                    <svg
                        xmlns="http://www.w3.org/2000/svg"
                        width="16" height="16"
                        viewBox="0 0 24 24"
                        fill="none"
                        stroke="currentColor"
                        stroke-width="2"
                        stroke-linecap="round"
                        stroke-linejoin="round"
                        class="size-4"
                    >
                        <circle cx="13.5" cy="6.5" r=".5" fill="currentColor"/>
                        <circle cx="17.5" cy="10.5" r=".5" fill="currentColor"/>
                        <circle cx="8.5" cy="7.5" r=".5" fill="currentColor"/>
                        <circle cx="6.5" cy="12.5" r=".5" fill="currentColor"/>
                        <path d="M12 2C6.5 2 2 6.5 2 12s4.5 10 10 10c.926 0 1.648-.746 1.648-1.688 0-.437-.18-.835-.437-1.125-.29-.289-.438-.652-.438-1.125a1.64 1.64 0 0 1 1.668-1.668h1.996c3.051 0 5.555-2.503 5.555-5.554C21.965 6.012 17.461 2 12 2z"/>
                    </svg>
                    "Theme"
                </button>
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
                                <CheckIcon active/>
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
                                    <CheckIcon active/>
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
                                    <CheckIcon active/>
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
                                    <CheckIcon active/>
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

/// Small check-mark icon, visible when `active` is true.
#[component]
fn CheckIcon(active: Signal<bool>) -> impl IntoView {
    view! {
        <svg
            xmlns="http://www.w3.org/2000/svg"
            width="16" height="16"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
            class="size-4"
            class=("opacity-100", move || active.get())
            class=("opacity-0", move || !active.get())
        >
            <path d="M20 6 9 17l-5-5"/>
        </svg>
    }
}
