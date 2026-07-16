use leptos::prelude::*;

use leptos_opsis::avatar::*;
use leptos_opsis::badge::{Badge, BadgeVariant};
use leptos_opsis::breadcrumb::*;
use leptos_opsis::button::{Button, ButtonSize, ButtonVariant};
use leptos_opsis::button_group::*;
use leptos_opsis::card::*;
use leptos_opsis::checkbox::Checkbox;
use leptos_opsis::collapsible::*;
use leptos_opsis::command::*;
use leptos_opsis::dialog::*;
use leptos_opsis::dropdown_menu::*;

use leptos_opsis::field::*;
use leptos_opsis::icons::*;
use leptos_opsis::input::Input;
use leptos_opsis::input_group::*;
use leptos_opsis::item::*;
use leptos_opsis::label::Label;
use leptos_opsis::popover::*;
use leptos_opsis::progress::Progress;
use leptos_opsis::radio_group::*;
use leptos_opsis::select::*;
use leptos_opsis::separator::Separator;
use leptos_opsis::sheet::*;
use leptos_opsis::sidebar::*;
use leptos_opsis::spinner::Spinner;
use leptos_opsis::switch::{Switch, SwitchSize};
use leptos_opsis::tabs::{
    Tabs, TabsContent, TabsList, TabsListVariant, TabsOrientation, TabsTrigger,
};
use leptos_opsis::theme::{ModeToggle, ThemeCustomizer};
use leptos_opsis::toast::*;
use leptos_opsis::toggle::{Toggle, ToggleSize, ToggleVariant};
use leptos_opsis::tooltip::*;

#[component]
pub fn DemoPage() -> impl IntoView {
    let count = RwSignal::new(0);
    let on_click = move |_| *count.write() += 1;

    view! {
        <div class="min-h-screen bg-background text-foreground">
            // Top bar
            <header class="sticky top-0 z-50 flex items-center justify-between border-b bg-background/95 px-6 py-3 backdrop-blur supports-[backdrop-filter]:bg-background/60">
                <h1 class="text-lg font-semibold">"Opsis Component Gallery"</h1>
                <div class="flex items-center gap-2">
                    <ThemeCustomizer/>
                    <ModeToggle/>
                </div>
            </header>

            // Main grid
            <div class="mx-auto max-w-6xl px-6 py-10">
                <div class="grid grid-cols-1 gap-6 md:grid-cols-2 lg:grid-cols-3">

                    // ── Buttons: Variants ────────────────────────
                    <Card>
                        <CardHeader>
                            <CardTitle>"Button Variants"</CardTitle>
                            <CardDescription>"All six shadcn button variants"</CardDescription>
                        </CardHeader>
                        <CardContent class="flex flex-wrap gap-2">
                            <Button on:click=on_click>
                                "Count: " {count}
                            </Button>
                            <Button variant=ButtonVariant::Secondary>"Secondary"</Button>
                            <Button variant=ButtonVariant::Destructive>"Destructive"</Button>
                            <Button variant=ButtonVariant::Outline>"Outline"</Button>
                            <Button variant=ButtonVariant::Ghost>"Ghost"</Button>
                            <Button variant=ButtonVariant::Link>"Link"</Button>
                        </CardContent>
                    </Card>

                    // ── Buttons: Sizes ───────────────────────────
                    <Card>
                        <CardHeader>
                            <CardTitle>"Button Sizes"</CardTitle>
                            <CardDescription>"xs, sm, default, lg"</CardDescription>
                        </CardHeader>
                        <CardContent class="flex flex-wrap items-center gap-2">
                            <Button size=ButtonSize::Xs>"Extra Small"</Button>
                            <Button size=ButtonSize::Sm>"Small"</Button>
                            <Button>"Default"</Button>
                            <Button size=ButtonSize::Lg>"Large"</Button>
                        </CardContent>
                    </Card>

                    // ── Buttons: Icons & Loading ─────────────────
                    <Card>
                        <CardHeader>
                            <CardTitle>"Icons & Loading"</CardTitle>
                            <CardDescription>"Icon buttons, with-icon, loading states"</CardDescription>
                        </CardHeader>
                        <CardContent class="flex flex-wrap items-center gap-2">
                            <Button size=ButtonSize::Icon>
                                <CircleArrowUpIcon/>
                            </Button>
                            <Button size=ButtonSize::Icon class="rounded-full">
                                <ArrowRightIcon/>
                            </Button>
                            <Button variant=ButtonVariant::Outline>
                                <GithubIcon/>
                                "Branch"
                            </Button>
                            <Button disabled=true>
                                <Spinner/>
                                "Generating"
                            </Button>
                            <Button variant=ButtonVariant::Secondary disabled=true>
                                <Spinner/>
                                "Downloading"
                            </Button>
                        </CardContent>
                    </Card>

                    // ── Badges ───────────────────────────────────
                    <Card class="md:col-span-2">
                        <CardHeader>
                            <CardTitle>"Badges"</CardTitle>
                            <CardDescription>"Variants, with icon, spinner, link, and custom colors"</CardDescription>
                        </CardHeader>
                        <CardContent class="flex flex-col gap-4">
                            // Variants
                            <div class="flex flex-wrap items-center gap-2">
                                <Badge>"Default"</Badge>
                                <Badge variant=BadgeVariant::Secondary>"Secondary"</Badge>
                                <Badge variant=BadgeVariant::Destructive>"Destructive"</Badge>
                                <Badge variant=BadgeVariant::Outline>"Outline"</Badge>
                                <Badge variant=BadgeVariant::Ghost>"Ghost"</Badge>
                                <Badge variant=BadgeVariant::Link>"Link"</Badge>
                            </div>
                            // With icon, spinner, link, custom colors
                            <div class="flex flex-wrap items-center gap-2">
                                <Badge>
                                    <svg data-icon="inline-start" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><path d="m9 12 2 2 4-4"/></svg>
                                    "With Icon"
                                </Badge>
                                <Badge variant=BadgeVariant::Secondary>
                                    <Spinner/>
                                    "Loading"
                                </Badge>
                                <Badge href="#link">
                                    "Open Link"
                                    <svg data-icon="inline-end" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M7 7h10v10"/><path d="M7 17 17 7"/></svg>
                                </Badge>
                                // Intentional custom colors — demo of class override capability
                                <Badge class="bg-sky-500 text-white">"Custom"</Badge>
                                <Badge class="bg-emerald-500/15 text-emerald-700 dark:text-emerald-400">"Success"</Badge>
                            </div>
                        </CardContent>
                    </Card>

                    // ── Button Groups ────────────────────────────
                    <Card>
                        <CardHeader>
                            <CardTitle>"Button Groups"</CardTitle>
                            <CardDescription>"Horizontal, vertical, with separators"</CardDescription>
                        </CardHeader>
                        <CardContent class="flex flex-wrap items-start gap-4">
                            <ButtonGroup>
                                <Button variant=ButtonVariant::Outline>"Archive"</Button>
                                <Button variant=ButtonVariant::Outline>"Report"</Button>
                                <Button variant=ButtonVariant::Outline>"Snooze"</Button>
                            </ButtonGroup>
                            <ButtonGroup>
                                <Button>"Copy"</Button>
                                <ButtonGroupSeparator/>
                                <Button>"Paste"</Button>
                            </ButtonGroup>
                            <ButtonGroup orientation=ButtonGroupOrientation::Vertical>
                                <Button variant=ButtonVariant::Outline size=ButtonSize::Icon>
                                    <svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14"/></svg>
                                </Button>
                                <Button variant=ButtonVariant::Outline size=ButtonSize::Icon>
                                    <svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14"/><path d="M12 5v14"/></svg>
                                </Button>
                            </ButtonGroup>
                        </CardContent>
                    </Card>

                    // ── Dropdown Menus ───────────────────────────
                    <Card class="overflow-visible">
                        <CardHeader>
                            <CardTitle>"Dropdown Menus"</CardTitle>
                            <CardDescription>"Standalone and combined with button group"</CardDescription>
                        </CardHeader>
                        <CardContent class="flex flex-wrap items-center gap-3">
                            <DropdownMenu>
                                <DropdownMenuTrigger>
                                    <Button variant=ButtonVariant::Outline>"Open"</Button>
                                </DropdownMenuTrigger>
                                <DropdownMenuContent align=ContentAlign::Start>
                                    <DropdownMenuLabel>"My Account"</DropdownMenuLabel>
                                    <DropdownMenuSeparator/>
                                    <DropdownMenuGroup>
                                        <DropdownMenuItem>"Profile"</DropdownMenuItem>
                                        <DropdownMenuItem>"Billing"</DropdownMenuItem>
                                        <DropdownMenuItem>"Settings"</DropdownMenuItem>
                                    </DropdownMenuGroup>
                                    <DropdownMenuSeparator/>
                                    <DropdownMenuItem>"Log out"</DropdownMenuItem>
                                </DropdownMenuContent>
                            </DropdownMenu>
                            <ButtonGroup>
                                <Button variant=ButtonVariant::Outline>"Follow"</Button>
                                <ButtonGroupSeparator/>
                                <DropdownMenu>
                                    <DropdownMenuTrigger>
                                        <Button variant=ButtonVariant::Outline size=ButtonSize::Icon>
                                            <svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m6 9 6 6 6-6"/></svg>
                                        </Button>
                                    </DropdownMenuTrigger>
                                    <DropdownMenuContent>
                                        <DropdownMenuGroup>
                                            <DropdownMenuItem>
                                                <svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12.586 2.586A2 2 0 0 0 11.172 2H4a2 2 0 0 0-2 2v7.172a2 2 0 0 0 .586 1.414l8.704 8.704a2.426 2.426 0 0 0 3.42 0l6.58-6.58a2.426 2.426 0 0 0 0-3.42z"/><circle cx="7.5" cy="7.5" r=".5" fill="currentColor"/></svg>
                                                "Mute"
                                            </DropdownMenuItem>
                                            <DropdownMenuItem>
                                                <svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 15s1-1 4-1 5 2 8 2 4-1 4-1V3s-1 1-4 1-5-2-8-2-4 1-4 1z"/><line x1="4" x2="4" y1="22" y2="15"/></svg>
                                                "Report"
                                            </DropdownMenuItem>
                                            <DropdownMenuSeparator/>
                                            <DropdownMenuItem variant=DropdownMenuItemVariant::Destructive>
                                                <svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><path d="m4.9 4.9 14.2 14.2"/></svg>
                                                "Block"
                                            </DropdownMenuItem>
                                        </DropdownMenuGroup>
                                    </DropdownMenuContent>
                                </DropdownMenu>
                            </ButtonGroup>
                        </CardContent>
                    </Card>

                    // ── Avatars ──────────────────────────────────
                    <Card>
                        <CardHeader>
                            <CardTitle>"Avatars"</CardTitle>
                            <CardDescription>"Sizes, badges, and groups"</CardDescription>
                        </CardHeader>
                        <CardContent class="flex flex-col gap-4">
                            <div class="flex flex-wrap items-center gap-3">
                                <Avatar size=AvatarSize::Sm>
                                    <AvatarImage src="https://github.com/rnowak.png" alt="@ronotc"/>
                                    <AvatarFallback>"RN"</AvatarFallback>
                                </Avatar>
                                <Avatar>
                                    <AvatarImage src="https://github.com/rnowak.png" alt="@theCarlG"/>
                                    <AvatarFallback>"CG"</AvatarFallback>
                                    <AvatarBadge class="bg-green-600 dark:bg-green-800"/>
                                </Avatar>
                                <Avatar size=AvatarSize::Lg>
                                    <AvatarImage src="https://github.com/rnowak.png" alt="@aronisstav"/>
                                    <AvatarFallback>"SA"</AvatarFallback>
                                </Avatar>
                            </div>
                            <AvatarGroup>
                                <Avatar>
                                    <AvatarImage src="https://github.com/rnowak.png" alt="@ronotc"/>
                                    <AvatarFallback>"CN"</AvatarFallback>
                                </Avatar>
                                <Avatar>
                                    <AvatarImage src="https://github.com/rnowak.png" alt="@theCarlG"/>
                                    <AvatarFallback>"CG"</AvatarFallback>
                                </Avatar>
                                <Avatar>
                                    <AvatarImage src="https://github.com/rnowak.png" alt="@aronisstav"/>
                                    <AvatarFallback>"SA"</AvatarFallback>
                                </Avatar>
                                <AvatarGroupCount>"+3"</AvatarGroupCount>
                            </AvatarGroup>
                        </CardContent>
                    </Card>

                    // ── Card Example ─────────────────────────────
                    <Card>
                        <CardHeader>
                            <CardTitle>"Card with Actions"</CardTitle>
                            <CardDescription>"Header, content, and footer layout"</CardDescription>
                        </CardHeader>
                        <CardContent>
                            <p class="text-sm text-muted-foreground">
                                "This card uses the exact same Tailwind classes as shadcn/ui \u{2014} no JavaScript, no React."
                            </p>
                        </CardContent>
                        <CardFooter class="gap-2">
                            <Button variant=ButtonVariant::Outline>"Cancel"</Button>
                            <Button>"Submit"</Button>
                        </CardFooter>
                    </Card>

                    // ── Progress ─────────────────────────────────
                    <Card>
                        <CardHeader>
                            <CardTitle>"Progress"</CardTitle>
                            <CardDescription>"Completion indicator with animated fill"</CardDescription>
                        </CardHeader>
                        <CardContent class="flex flex-col gap-4">
                            <Progress value=Signal::derive(|| 33.0)/>
                            <Progress value=Signal::derive(|| 66.0)/>
                            <ProgressDemo/>
                        </CardContent>
                    </Card>

                    // ── Items ────────────────────────────────────
                    <Card class="md:col-span-2 lg:col-span-3">
                        <CardHeader>
                            <CardTitle>"Items"</CardTitle>
                            <CardDescription>"Versatile content display with media, title, description, and actions"</CardDescription>
                        </CardHeader>
                        <CardContent class="flex flex-col gap-6">
                            // -- Variants --
                            <div class="flex flex-col gap-2">
                                <p class="text-xs font-medium text-muted-foreground">"Variants"</p>
                                <Item>
                                    <ItemMedia variant=ItemMediaVariant::Icon>
                                        <BellIcon/>
                                    </ItemMedia>
                                    <ItemContent>
                                        <ItemTitle>"Default Variant"</ItemTitle>
                                        <ItemDescription>"Transparent background with no border."</ItemDescription>
                                    </ItemContent>
                                    <ItemActions>
                                        <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"Review"</Button>
                                    </ItemActions>
                                </Item>
                                <Item variant=ItemVariant::Outline>
                                    <ItemMedia variant=ItemMediaVariant::Icon>
                                        <ShieldIcon/>
                                    </ItemMedia>
                                    <ItemContent>
                                        <ItemTitle>"Outline Variant"</ItemTitle>
                                        <ItemDescription>"Outlined style with a visible border."</ItemDescription>
                                    </ItemContent>
                                    <ItemActions>
                                        <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"Details"</Button>
                                    </ItemActions>
                                </Item>
                                <Item variant=ItemVariant::Muted>
                                    <ItemMedia variant=ItemMediaVariant::Icon>
                                        <InfoIcon/>
                                    </ItemMedia>
                                    <ItemContent>
                                        <ItemTitle>"Muted Variant"</ItemTitle>
                                        <ItemDescription>"Muted background for secondary content."</ItemDescription>
                                    </ItemContent>
                                    <ItemActions>
                                        <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"Dismiss"</Button>
                                    </ItemActions>
                                </Item>
                            </div>

                            <Separator/>

                            // -- Sizes --
                            <div class="flex flex-col gap-2">
                                <p class="text-xs font-medium text-muted-foreground">"Sizes"</p>
                                <Item variant=ItemVariant::Outline>
                                    <ItemContent>
                                        <ItemTitle>"Default Size"</ItemTitle>
                                        <ItemDescription>"The standard size for most use cases."</ItemDescription>
                                    </ItemContent>
                                </Item>
                                <Item variant=ItemVariant::Outline size=ItemSize::Sm>
                                    <ItemContent>
                                        <ItemTitle>"Small Size"</ItemTitle>
                                        <ItemDescription>"A compact size for dense layouts."</ItemDescription>
                                    </ItemContent>
                                </Item>
                                <Item variant=ItemVariant::Outline size=ItemSize::Xs>
                                    <ItemContent>
                                        <ItemTitle>"Extra Small Size"</ItemTitle>
                                        <ItemDescription>"The most compact size available."</ItemDescription>
                                    </ItemContent>
                                </Item>
                            </div>

                            <Separator/>

                            // -- Image media --
                            <div class="flex flex-col gap-2">
                                <p class="text-xs font-medium text-muted-foreground">"With Image Media"</p>
                                <ItemGroup>
                                    <Item>
                                        <ItemMedia variant=ItemMediaVariant::Image>
                                            <img src="https://avatar.vercel.sh/Midnight%20City%20Lights" alt="Album art"/>
                                        </ItemMedia>
                                        <ItemContent>
                                            <ItemTitle>"Midnight City Lights"</ItemTitle>
                                            <ItemDescription>"Electric Nights \u{2022} Neon Dreams"</ItemDescription>
                                        </ItemContent>
                                        <ItemActions>
                                            <span class="text-sm text-muted-foreground">"3:45"</span>
                                        </ItemActions>
                                    </Item>
                                    <Item>
                                        <ItemMedia variant=ItemMediaVariant::Image>
                                            <img src="https://avatar.vercel.sh/Coffee%20Shop" alt="Album art"/>
                                        </ItemMedia>
                                        <ItemContent>
                                            <ItemTitle>"Coffee Shop Conversations"</ItemTitle>
                                            <ItemDescription>"Urban Stories \u{2022} The Morning Brew"</ItemDescription>
                                        </ItemContent>
                                        <ItemActions>
                                            <span class="text-sm text-muted-foreground">"4:05"</span>
                                        </ItemActions>
                                    </Item>
                                </ItemGroup>
                            </div>

                            <Separator/>

                            // -- Link items --
                            <div class="flex flex-col gap-2">
                                <p class="text-xs font-medium text-muted-foreground">"Link Items"</p>
                                <Item href="#docs" variant=ItemVariant::Outline>
                                    <ItemMedia variant=ItemMediaVariant::Icon>
                                        <BookIcon/>
                                    </ItemMedia>
                                    <ItemContent>
                                        <ItemTitle>"Documentation"</ItemTitle>
                                        <ItemDescription>"Learn how to get started with our components."</ItemDescription>
                                    </ItemContent>
                                </Item>
                                <Item href="https://github.com" target="_blank" rel="noopener noreferrer" variant=ItemVariant::Outline>
                                    <ItemMedia variant=ItemMediaVariant::Icon>
                                        <ExternalLinkIcon/>
                                    </ItemMedia>
                                    <ItemContent>
                                        <ItemTitle>"External Resource"</ItemTitle>
                                        <ItemDescription>"Opens in a new tab with security attributes."</ItemDescription>
                                    </ItemContent>
                                    <ItemActions>
                                        <ArrowUpRightIcon class="text-muted-foreground"/>
                                    </ItemActions>
                                </Item>
                            </div>
                        </CardContent>
                    </Card>

                    // ── Label & Input ────────────────────────────
                    <Card>
                        <CardHeader>
                            <CardTitle>"Label & Input"</CardTitle>
                            <CardDescription>"Standalone label and input components"</CardDescription>
                        </CardHeader>
                        <CardContent class="flex flex-col gap-4">
                            <div class="flex flex-col gap-2">
                                <Label for_id="demo-email">"Email"</Label>
                                <Input r#type="email" id="demo-email" placeholder="you@example.com"/>
                            </div>
                            <div class="flex flex-col gap-2">
                                <Label>"Disabled"</Label>
                                <Input placeholder="Can't touch this" disabled=true/>
                            </div>
                            <div class="flex flex-col gap-2">
                                <Label>"File Upload"</Label>
                                <Input r#type="file"/>
                            </div>
                        </CardContent>
                    </Card>

                    // ── Field ────────────────────────────────────
                    <Card class="md:col-span-2">
                        <CardHeader>
                            <CardTitle>"Field"</CardTitle>
                            <CardDescription>"Form fields with labels, descriptions, errors, and orientations"</CardDescription>
                        </CardHeader>
                        <CardContent class="flex flex-col gap-6">
                            <FieldGroup>
                                <Field>
                                    <FieldLabel>"Username"</FieldLabel>
                                    <Input placeholder="@shadcn"/>
                                    <FieldDescription>"Choose a unique username for your account."</FieldDescription>
                                </Field>
                                <Field>
                                    <FieldLabel>"Email"</FieldLabel>
                                    <Input r#type="email" placeholder="you@example.com"/>
                                    <FieldDescription>"We\u{2019}ll send updates to this address."</FieldDescription>
                                </Field>
                            </FieldGroup>
                            <Separator/>
                            <div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
                                <Field data_disabled=true>
                                    <FieldLabel>"Disabled"</FieldLabel>
                                    <Input placeholder="Locked field" disabled=true/>
                                    <FieldDescription>"This field is currently disabled."</FieldDescription>
                                </Field>
                                <Field data_invalid=true>
                                    <FieldLabel>"Invalid"</FieldLabel>
                                    <Input placeholder="Bad value" aria_invalid=true/>
                                    <FieldError>"This field contains validation errors."</FieldError>
                                </Field>
                            </div>
                            <Separator/>
                            <Field orientation=FieldOrientation::Horizontal>
                                <FieldLabel>"Search"</FieldLabel>
                                <Input placeholder="Search\u{2026}"/>
                            </Field>
                        </CardContent>
                    </Card>

                    // ── Choice Card ──────────────────────────────
                    <Card class="md:col-span-2">
                        <CardHeader>
                            <CardTitle>"Choice Card"</CardTitle>
                            <CardDescription>"Selectable field groups using FieldLabel wrapping Field + Checkbox"</CardDescription>
                        </CardHeader>
                        <CardContent>
                            <FieldSet>
                                <FieldLegend variant=FieldLegendVariant::Label>"Compute Environment"</FieldLegend>
                                <FieldDescription>"Select the compute environment for your cluster."</FieldDescription>
                                <FieldGroup>
                                    <FieldLabel>
                                        <Field orientation=FieldOrientation::Horizontal>
                                            <Checkbox />
                                            <FieldContent>
                                                <FieldTitle>"Kubernetes"</FieldTitle>
                                                <FieldDescription>"Run GPU workloads on a K8s cluster."</FieldDescription>
                                            </FieldContent>
                                        </Field>
                                    </FieldLabel>
                                    <FieldLabel>
                                        <Field orientation=FieldOrientation::Horizontal>
                                            <Checkbox />
                                            <FieldContent>
                                                <FieldTitle>"Virtual Machine"</FieldTitle>
                                                <FieldDescription>"Access a cluster to run GPU workloads."</FieldDescription>
                                            </FieldContent>
                                        </Field>
                                    </FieldLabel>
                                    <FieldLabel>
                                        <Field orientation=FieldOrientation::Horizontal>
                                            <Checkbox />
                                            <FieldContent>
                                                <FieldTitle>"Bare Metal"</FieldTitle>
                                                <FieldDescription>"Direct hardware access for maximum performance."</FieldDescription>
                                            </FieldContent>
                                        </Field>
                                    </FieldLabel>
                                </FieldGroup>
                            </FieldSet>
                        </CardContent>
                    </Card>

                    // ── Radio Group ──────────────────────────────
                    <Card class="md:col-span-2">
                        <CardHeader>
                            <CardTitle>"Radio Group"</CardTitle>
                            <CardDescription>"Exclusive selection with descriptions, choice cards, fieldset, disabled, and invalid states"</CardDescription>
                        </CardHeader>
                        <CardContent class="flex flex-col gap-8">

                            // -- Basic usage --
                            <div>
                                <p class="text-sm font-medium mb-3">"Basic"</p>
                                <RadioGroup default_value="option-one".to_string()>
                                    <Field orientation=FieldOrientation::Horizontal>
                                        <RadioGroupItem value="option-one"/>
                                        <FieldLabel>"Default"</FieldLabel>
                                    </Field>
                                    <Field orientation=FieldOrientation::Horizontal>
                                        <RadioGroupItem value="option-two"/>
                                        <FieldLabel>"Comfortable"</FieldLabel>
                                    </Field>
                                    <Field orientation=FieldOrientation::Horizontal>
                                        <RadioGroupItem value="option-three"/>
                                        <FieldLabel>"Compact"</FieldLabel>
                                    </Field>
                                </RadioGroup>
                            </div>

                            <Separator />

                            // -- With descriptions --
                            <div>
                                <p class="text-sm font-medium mb-3">"With Descriptions"</p>
                                <RadioGroup default_value="default".to_string()>
                                    <Field orientation=FieldOrientation::Horizontal>
                                        <RadioGroupItem value="default"/>
                                        <FieldContent>
                                            <FieldLabel>"Default"</FieldLabel>
                                            <FieldDescription>"Standard spacing for most use cases."</FieldDescription>
                                        </FieldContent>
                                    </Field>
                                    <Field orientation=FieldOrientation::Horizontal>
                                        <RadioGroupItem value="comfortable"/>
                                        <FieldContent>
                                            <FieldLabel>"Comfortable"</FieldLabel>
                                            <FieldDescription>"More space between elements."</FieldDescription>
                                        </FieldContent>
                                    </Field>
                                    <Field orientation=FieldOrientation::Horizontal>
                                        <RadioGroupItem value="compact"/>
                                        <FieldContent>
                                            <FieldLabel>"Compact"</FieldLabel>
                                            <FieldDescription>"Minimal spacing for dense layouts."</FieldDescription>
                                        </FieldContent>
                                    </Field>
                                </RadioGroup>
                            </div>

                            <Separator />

                            // -- Choice Card with RadioGroupItem --
                            <div>
                                <p class="text-sm font-medium mb-3">"Choice Card"</p>
                                <RadioGroup default_value="plus".to_string()>
                                    <FieldGroup>
                                        <FieldLabel>
                                            <Field orientation=FieldOrientation::Horizontal>
                                                <RadioGroupItem value="plus"/>
                                                <FieldContent>
                                                    <FieldTitle>"Plus"</FieldTitle>
                                                    <FieldDescription>"For individuals and small teams."</FieldDescription>
                                                </FieldContent>
                                            </Field>
                                        </FieldLabel>
                                        <FieldLabel>
                                            <Field orientation=FieldOrientation::Horizontal>
                                                <RadioGroupItem value="pro"/>
                                                <FieldContent>
                                                    <FieldTitle>"Pro"</FieldTitle>
                                                    <FieldDescription>"For growing businesses."</FieldDescription>
                                                </FieldContent>
                                            </Field>
                                        </FieldLabel>
                                        <FieldLabel>
                                            <Field orientation=FieldOrientation::Horizontal>
                                                <RadioGroupItem value="enterprise"/>
                                                <FieldContent>
                                                    <FieldTitle>"Enterprise"</FieldTitle>
                                                    <FieldDescription>"For large teams and enterprises."</FieldDescription>
                                                </FieldContent>
                                            </Field>
                                        </FieldLabel>
                                    </FieldGroup>
                                </RadioGroup>
                            </div>

                            <Separator />

                            // -- Fieldset --
                            <div>
                                <p class="text-sm font-medium mb-3">"Fieldset"</p>
                                <RadioGroup default_value="monthly".to_string()>
                                    <FieldSet>
                                        <FieldLegend variant=FieldLegendVariant::Label>"Subscription Plan"</FieldLegend>
                                        <FieldDescription>"Yearly and lifetime plans offer significant savings."</FieldDescription>
                                        <FieldGroup>
                                            <Field orientation=FieldOrientation::Horizontal>
                                                <RadioGroupItem value="monthly"/>
                                                <FieldLabel>"Monthly ($9.99/month)"</FieldLabel>
                                            </Field>
                                            <Field orientation=FieldOrientation::Horizontal>
                                                <RadioGroupItem value="yearly"/>
                                                <FieldLabel>"Yearly ($99.99/year)"</FieldLabel>
                                            </Field>
                                            <Field orientation=FieldOrientation::Horizontal>
                                                <RadioGroupItem value="lifetime"/>
                                                <FieldLabel>"Lifetime ($299.99)"</FieldLabel>
                                            </Field>
                                        </FieldGroup>
                                    </FieldSet>
                                </RadioGroup>
                            </div>

                            <Separator />

                            // -- Disabled --
                            <div>
                                <p class="text-sm font-medium mb-3">"Disabled"</p>
                                <RadioGroup default_value="opt-2".to_string()>
                                    <Field orientation=FieldOrientation::Horizontal data_disabled=true>
                                        <RadioGroupItem value="opt-1" disabled=true/>
                                        <FieldLabel>"Disabled"</FieldLabel>
                                    </Field>
                                    <Field orientation=FieldOrientation::Horizontal>
                                        <RadioGroupItem value="opt-2"/>
                                        <FieldLabel>"Option 2"</FieldLabel>
                                    </Field>
                                    <Field orientation=FieldOrientation::Horizontal>
                                        <RadioGroupItem value="opt-3"/>
                                        <FieldLabel>"Option 3"</FieldLabel>
                                    </Field>
                                </RadioGroup>
                            </div>

                            <Separator />

                            // -- Invalid --
                            <div>
                                <p class="text-sm font-medium mb-3">"Invalid"</p>
                                <FieldSet>
                                    <FieldLegend variant=FieldLegendVariant::Label>"Notification Preferences"</FieldLegend>
                                    <FieldDescription>"Choose how you want to receive notifications."</FieldDescription>
                                    <RadioGroup>
                                        <FieldGroup>
                                            <Field orientation=FieldOrientation::Horizontal data_invalid=true>
                                                <RadioGroupItem value="email" aria_invalid=true/>
                                                <FieldLabel>"Email only"</FieldLabel>
                                            </Field>
                                            <Field orientation=FieldOrientation::Horizontal data_invalid=true>
                                                <RadioGroupItem value="sms" aria_invalid=true/>
                                                <FieldLabel>"SMS only"</FieldLabel>
                                            </Field>
                                            <Field orientation=FieldOrientation::Horizontal data_invalid=true>
                                                <RadioGroupItem value="both" aria_invalid=true/>
                                                <FieldLabel>"Both Email & SMS"</FieldLabel>
                                            </Field>
                                        </FieldGroup>
                                    </RadioGroup>
                                    <FieldError>"Please select a notification preference."</FieldError>
                                </FieldSet>
                            </div>
                        </CardContent>
                    </Card>

                    // ── Checkbox ─────────────────────────────────
                    <Card>
                        <CardHeader>
                            <CardTitle>"Checkbox"</CardTitle>
                            <CardDescription>"Toggle controls with labels, descriptions, and states"</CardDescription>
                        </CardHeader>
                        <CardContent class="flex flex-col gap-4">
                            <Field orientation=FieldOrientation::Horizontal>
                                <Checkbox />
                                <FieldLabel>"Accept terms and conditions"</FieldLabel>
                            </Field>
                            <Field orientation=FieldOrientation::Horizontal>
                                <Checkbox default_checked=true />
                                <FieldContent>
                                    <FieldLabel>"Marketing emails"</FieldLabel>
                                    <FieldDescription>"Receive emails about new products and features."</FieldDescription>
                                </FieldContent>
                            </Field>
                            <Field orientation=FieldOrientation::Horizontal data_disabled=true>
                                <Checkbox disabled=true />
                                <FieldLabel>"Disabled"</FieldLabel>
                            </Field>
                            <Separator />
                            <FieldLabel>
                                <Field orientation=FieldOrientation::Horizontal>
                                    <Checkbox />
                                    <FieldContent>
                                        <FieldTitle>"Enable notifications"</FieldTitle>
                                        <FieldDescription>"You can enable or disable notifications at any time."</FieldDescription>
                                    </FieldContent>
                                </Field>
                            </FieldLabel>
                        </CardContent>
                    </Card>

                    // ── Switch ───────────────────────────────────
                    <Card>
                        <CardHeader>
                            <CardTitle>"Switch"</CardTitle>
                            <CardDescription>"A toggle switch for on/off states"</CardDescription>
                        </CardHeader>
                        <CardContent class="flex flex-col gap-4">
                            <Field orientation=FieldOrientation::Horizontal>
                                <Switch />
                                <FieldLabel>"Airplane Mode"</FieldLabel>
                            </Field>
                            <Field orientation=FieldOrientation::Horizontal>
                                <Switch default_checked=true />
                                <FieldContent>
                                    <FieldLabel>"Wi-Fi"</FieldLabel>
                                    <FieldDescription>"Connect to nearby wireless networks."</FieldDescription>
                                </FieldContent>
                            </Field>
                            <Separator />
                            <div class="flex items-center gap-4">
                                <Switch />
                                <Switch size=SwitchSize::Sm />
                            </div>
                            <Separator />
                            <Field orientation=FieldOrientation::Horizontal data_disabled=true>
                                <Switch disabled=true />
                                <FieldLabel>"Disabled"</FieldLabel>
                            </Field>
                        </CardContent>
                    </Card>

                    // ── Toggle ───────────────────────────────────
                    <Card>
                        <CardHeader>
                            <CardTitle>"Toggle"</CardTitle>
                            <CardDescription>"A two-state button that can be on or off"</CardDescription>
                        </CardHeader>
                        <CardContent class="flex flex-col gap-4">
                            <div class="flex flex-wrap items-center gap-2">
                                <Toggle>
                                    <BoldIcon />
                                </Toggle>
                                <Toggle>
                                    <ItalicIcon />
                                </Toggle>
                                <Toggle>
                                    <UnderlineIcon />
                                </Toggle>
                            </div>
                            <Separator />
                            <div class="flex flex-wrap items-center gap-2">
                                <Toggle variant=ToggleVariant::Outline>
                                    <BoldIcon />
                                </Toggle>
                                <Toggle variant=ToggleVariant::Outline>
                                    <ItalicIcon />
                                    " Italic"
                                </Toggle>
                            </div>
                            <Separator />
                            <div class="flex flex-wrap items-center gap-2">
                                <Toggle size=ToggleSize::Sm>
                                    <BoldIcon />
                                </Toggle>
                                <Toggle>
                                    <BoldIcon />
                                </Toggle>
                                <Toggle size=ToggleSize::Lg>
                                    <BoldIcon />
                                </Toggle>
                            </div>
                            <Separator />
                            <div class="flex flex-wrap items-center gap-2">
                                <Toggle disabled=true>
                                    <BoldIcon />
                                </Toggle>
                                <Toggle default_pressed=true>
                                    <StarIcon />
                                    " Starred"
                                </Toggle>
                            </div>
                        </CardContent>
                    </Card>

                    // ── Input Group ──────────────────────────────
                    <Card class="lg:col-span-3">
                        <CardHeader>
                            <CardTitle>"Input Group"</CardTitle>
                            <CardDescription>"Inputs with addons, icons, text, and buttons"</CardDescription>
                        </CardHeader>
                        <CardContent class="flex flex-col gap-4">
                            <div class="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3">
                                // Icon start
                                <Field>
                                    <FieldLabel>"Search"</FieldLabel>
                                    <InputGroup>
                                        <InputGroupInput placeholder="Search\u{2026}"/>
                                        <InputGroupAddon>
                                            <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/></svg>
                                        </InputGroupAddon>
                                    </InputGroup>
                                </Field>
                                // Icon end
                                <Field>
                                    <FieldLabel>"Email"</FieldLabel>
                                    <InputGroup>
                                        <InputGroupInput r#type="email" placeholder="you@example.com"/>
                                        <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                                            <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="20" height="16" x="2" y="4" rx="2"/><path d="m22 7-8.97 5.7a1.94 1.94 0 0 1-2.06 0L2 7"/></svg>
                                        </InputGroupAddon>
                                    </InputGroup>
                                </Field>
                                // Text prefix
                                <Field>
                                    <FieldLabel>"Website URL"</FieldLabel>
                                    <InputGroup>
                                        <InputGroupInput placeholder="example.com"/>
                                        <InputGroupAddon>
                                            <InputGroupText>"https://"</InputGroupText>
                                        </InputGroupAddon>
                                    </InputGroup>
                                </Field>
                                // Text suffix
                                <Field>
                                    <FieldLabel>"Price"</FieldLabel>
                                    <InputGroup>
                                        <InputGroupInput r#type="number" placeholder="0.00"/>
                                        <InputGroupAddon>
                                            <InputGroupText>"$"</InputGroupText>
                                        </InputGroupAddon>
                                        <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                                            <InputGroupText>"USD"</InputGroupText>
                                        </InputGroupAddon>
                                    </InputGroup>
                                </Field>
                                // Button
                                <Field>
                                    <FieldLabel>"Copy Link"</FieldLabel>
                                    <InputGroup>
                                        <InputGroupInput placeholder="https://example.com/link"/>
                                        <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                                            <InputGroupButton>
                                                <svg xmlns="http://www.w3.org/2000/svg" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="14" height="14" x="8" y="8" rx="2" ry="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/></svg>
                                                "Copy"
                                            </InputGroupButton>
                                        </InputGroupAddon>
                                    </InputGroup>
                                </Field>
                                // Search with button
                                <Field>
                                    <FieldLabel>"Search"</FieldLabel>
                                    <InputGroup>
                                        <InputGroupInput placeholder="Search\u{2026}"/>
                                        <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                                            <InputGroupButton size=InputGroupButtonSize::IconXs>
                                                <svg xmlns="http://www.w3.org/2000/svg" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/></svg>
                                            </InputGroupButton>
                                        </InputGroupAddon>
                                    </InputGroup>
                                </Field>
                            </div>
                        </CardContent>
                    </Card>

                    // ── Breadcrumb ───────────────────────────────
                    <Card class="overflow-visible md:col-span-2">
                        <CardHeader>
                            <CardTitle>"Breadcrumb"</CardTitle>
                            <CardDescription>"Navigation trail with links, separator, ellipsis, and dropdown"</CardDescription>
                        </CardHeader>
                        <CardContent class="flex flex-col gap-6">
                            // Simple breadcrumb
                            <Breadcrumb>
                                <BreadcrumbList>
                                    <BreadcrumbItem>
                                        <BreadcrumbLink href="#">"Home"</BreadcrumbLink>
                                    </BreadcrumbItem>
                                    <BreadcrumbSeparator/>
                                    <BreadcrumbItem>
                                        <BreadcrumbLink href="#">"Components"</BreadcrumbLink>
                                    </BreadcrumbItem>
                                    <BreadcrumbSeparator/>
                                    <BreadcrumbItem>
                                        <BreadcrumbPage>"Breadcrumb"</BreadcrumbPage>
                                    </BreadcrumbItem>
                                </BreadcrumbList>
                            </Breadcrumb>
                            // Collapsed with dropdown
                            <Breadcrumb>
                                <BreadcrumbList>
                                    <BreadcrumbItem>
                                        <BreadcrumbLink href="#">"Home"</BreadcrumbLink>
                                    </BreadcrumbItem>
                                    <BreadcrumbSeparator/>
                                    <BreadcrumbItem>
                                        <DropdownMenu>
                                            <DropdownMenuTrigger>
                                                <BreadcrumbEllipsis/>
                                            </DropdownMenuTrigger>
                                            <DropdownMenuContent align=ContentAlign::Start>
                                                <DropdownMenuItem>"Documentation"</DropdownMenuItem>
                                                <DropdownMenuItem>"Themes"</DropdownMenuItem>
                                                <DropdownMenuItem>"GitHub"</DropdownMenuItem>
                                            </DropdownMenuContent>
                                        </DropdownMenu>
                                    </BreadcrumbItem>
                                    <BreadcrumbSeparator/>
                                    <BreadcrumbItem>
                                        <BreadcrumbLink href="#">"Components"</BreadcrumbLink>
                                    </BreadcrumbItem>
                                    <BreadcrumbSeparator/>
                                    <BreadcrumbItem>
                                        <BreadcrumbPage>"Breadcrumb"</BreadcrumbPage>
                                    </BreadcrumbItem>
                                </BreadcrumbList>
                            </Breadcrumb>
                        </CardContent>
                    </Card>

                    // ── Collapsible ─────────────────────────────
                    <Card>
                        <CardHeader>
                            <CardTitle>"Collapsible"</CardTitle>
                            <CardDescription>"Expand/collapse with animated height transition"</CardDescription>
                        </CardHeader>
                        <CardContent class="flex flex-col gap-4">
                            <Collapsible default_open=true class="group/collapsible">
                                <CollapsibleTrigger class="flex w-full items-center gap-2 rounded-md border px-4 py-2 text-sm font-medium hover:bg-muted">
                                    <span>"@peduarte starred 3 repositories"</span>
                                    <ChevronRightIcon
                                        size=16
                                        class="ml-auto transition-transform group-data-[state=open]/collapsible:rotate-90"
                                    />
                                </CollapsibleTrigger>
                                <CollapsibleContent>
                                    <div class="flex flex-col gap-2 pt-2">
                                        <div class="rounded-md border px-4 py-2 text-sm">"@radix-ui/primitives"</div>
                                        <div class="rounded-md border px-4 py-2 text-sm">"@radix-ui/colors"</div>
                                        <div class="rounded-md border px-4 py-2 text-sm">"@stitches/react"</div>
                                    </div>
                                </CollapsibleContent>
                            </Collapsible>
                            <Collapsible class="group/collapsible">
                                <CollapsibleTrigger class="flex w-full items-center gap-2 rounded-md border px-4 py-2 text-sm font-medium hover:bg-muted">
                                    <span>"Starts closed"</span>
                                    <ChevronRightIcon
                                        size=16
                                        class="ml-auto transition-transform group-data-[state=open]/collapsible:rotate-90"
                                    />
                                </CollapsibleTrigger>
                                <CollapsibleContent>
                                    <div class="pt-2">
                                        <div class="rounded-md border px-4 py-2 text-sm text-muted-foreground">"Hidden until expanded."</div>
                                    </div>
                                </CollapsibleContent>
                            </Collapsible>
                        </CardContent>
                    </Card>

                    // ── Tooltip ──────────────────────────────────
                    <Card class="overflow-visible">
                        <CardHeader>
                            <CardTitle>"Tooltip"</CardTitle>
                            <CardDescription>"Hover tooltips on all four sides"</CardDescription>
                        </CardHeader>
                        <CardContent class="flex flex-wrap items-center justify-center gap-4">
                            <TooltipProvider>
                                <Tooltip>
                                    <TooltipTrigger>
                                        <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"Top"</Button>
                                    </TooltipTrigger>
                                    <TooltipContent side=TooltipSide::Top>
                                        "Tooltip on top"
                                    </TooltipContent>
                                </Tooltip>
                                <Tooltip>
                                    <TooltipTrigger>
                                        <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"Bottom"</Button>
                                    </TooltipTrigger>
                                    <TooltipContent>
                                        "Tooltip on bottom"
                                    </TooltipContent>
                                </Tooltip>
                                <Tooltip>
                                    <TooltipTrigger>
                                        <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"Left"</Button>
                                    </TooltipTrigger>
                                    <TooltipContent side=TooltipSide::Left>
                                        "Tooltip on left"
                                    </TooltipContent>
                                </Tooltip>
                                <Tooltip>
                                    <TooltipTrigger>
                                        <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"Right"</Button>
                                    </TooltipTrigger>
                                    <TooltipContent side=TooltipSide::Right>
                                        "Tooltip on right"
                                    </TooltipContent>
                                </Tooltip>
                            </TooltipProvider>
                        </CardContent>
                    </Card>

                    // ── Select ──────────────────────────────────
                    <Card>
                        <CardHeader>
                            <CardTitle>"Select"</CardTitle>
                            <CardDescription>"Styled dropdown select with keyboard navigation"</CardDescription>
                        </CardHeader>
                        <CardContent class="flex flex-col gap-4">
                            <SelectDemo/>
                        </CardContent>
                    </Card>

                    // ── Sidebar ──────────────────────────────────
                    <Card class="lg:col-span-3 overflow-hidden p-0">
                        <CardHeader class="px-6 pt-6 pb-4">
                            <CardTitle>"Sidebar"</CardTitle>
                            <CardDescription>"Collapsible sidebar with header, footer, groups, menus, badges, and rail"</CardDescription>
                        </CardHeader>
                        <div class="h-[40rem] border-t overflow-hidden rounded-b-xl" style="transform: translate(0)">
                            <SidebarDemoComponent/>
                        </div>
                    </Card>

                    // ── Toast ────────────────────────────────────
                    <Card>
                        <CardHeader>
                            <CardTitle>"Toast"</CardTitle>
                            <CardDescription>"Notifications via the toast system (Sonner-style)"</CardDescription>
                        </CardHeader>
                        <CardContent>
                            <div class="flex flex-wrap gap-2">
                                <Button
                                    variant=ButtonVariant::Outline
                                    size=ButtonSize::Sm
                                    on:click=move |_| toast("Event has been created")
                                >
                                    "Default"
                                </Button>
                                <Button
                                    variant=ButtonVariant::Outline
                                    size=ButtonSize::Sm
                                    on:click=move |_| toast_desc("Event has been created", "Monday, January 3rd at 6:00 PM")
                                >
                                    "With Description"
                                </Button>
                                <Button
                                    variant=ButtonVariant::Outline
                                    size=ButtonSize::Sm
                                    on:click=move |_| toast_success("Changes saved successfully")
                                >
                                    "Success"
                                </Button>
                                <Button
                                    variant=ButtonVariant::Outline
                                    size=ButtonSize::Sm
                                    on:click=move |_| toast_info("New update available")
                                >
                                    "Info"
                                </Button>
                                <Button
                                    variant=ButtonVariant::Outline
                                    size=ButtonSize::Sm
                                    on:click=move |_| toast_warning("Rate limit approaching")
                                >
                                    "Warning"
                                </Button>
                                <Button
                                    variant=ButtonVariant::Outline
                                    size=ButtonSize::Sm
                                    on:click=move |_| toast_error("Something went wrong")
                                >
                                    "Error"
                                </Button>
                            </div>
                        </CardContent>
                    </Card>

                    // ── Dialog ───────────────────────────────────
                    <Card>
                        <CardHeader>
                            <CardTitle>"Dialog"</CardTitle>
                            <CardDescription>"Modal dialog with overlay, header, footer, and close button"</CardDescription>
                        </CardHeader>
                        <CardContent>
                            <div class="flex flex-wrap gap-2">
                                <Dialog>
                                    <DialogTrigger>
                                        <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"Open Dialog"</Button>
                                    </DialogTrigger>
                                    <DialogContent>
                                        <DialogHeader>
                                            <DialogTitle>"Are you absolutely sure?"</DialogTitle>
                                            <DialogDescription>"This action cannot be undone. This will permanently delete your account and remove your data from our servers."</DialogDescription>
                                        </DialogHeader>
                                        <DialogFooter>
                                            <DialogClose>
                                                <Button variant=ButtonVariant::Outline>"Cancel"</Button>
                                            </DialogClose>
                                            <Button>"Continue"</Button>
                                        </DialogFooter>
                                    </DialogContent>
                                </Dialog>

                                <Dialog>
                                    <DialogTrigger>
                                        <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"No Close Button"</Button>
                                    </DialogTrigger>
                                    <DialogContent show_close_button=false>
                                        <DialogHeader>
                                            <DialogTitle>"Share this link"</DialogTitle>
                                            <DialogDescription>"Anyone with this link can view this resource."</DialogDescription>
                                        </DialogHeader>
                                        <DialogFooter show_close_button=true />
                                    </DialogContent>
                                </Dialog>
                            </div>
                        </CardContent>
                    </Card>

                    // ── Sheet ────────────────────────────────────
                    <Card>
                        <CardHeader>
                            <CardTitle>"Sheet"</CardTitle>
                            <CardDescription>"Slides in from any edge with overlay, focus trap, and Escape to close"</CardDescription>
                        </CardHeader>
                        <CardContent>
                            <div class="flex flex-wrap gap-2">
                                // Default (right)
                                <Sheet>
                                    <SheetTrigger>
                                        <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"Right"</Button>
                                    </SheetTrigger>
                                    <SheetContent>
                                        <SheetHeader>
                                            <SheetTitle>"Edit Profile"</SheetTitle>
                                            <SheetDescription>"Make changes to your profile here. Click save when you\u{2019}re done."</SheetDescription>
                                        </SheetHeader>
                                        <div class="grid gap-4 py-4">
                                            <div class="grid grid-cols-4 items-center gap-4">
                                                <Label class="text-right">"Name"</Label>
                                                <Input class="col-span-3" attr:placeholder="Enter your name" />
                                            </div>
                                            <div class="grid grid-cols-4 items-center gap-4">
                                                <Label class="text-right">"Username"</Label>
                                                <Input class="col-span-3" attr:placeholder="@username" />
                                            </div>
                                        </div>
                                        <SheetFooter>
                                            <SheetClose>
                                                <Button variant=ButtonVariant::Outline>"Cancel"</Button>
                                            </SheetClose>
                                            <Button>"Save changes"</Button>
                                        </SheetFooter>
                                    </SheetContent>
                                </Sheet>

                                // Left side
                                <Sheet>
                                    <SheetTrigger>
                                        <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"Left"</Button>
                                    </SheetTrigger>
                                    <SheetContent side=SheetSide::Left>
                                        <SheetHeader>
                                            <SheetTitle>"Navigation"</SheetTitle>
                                            <SheetDescription>"Browse the app sections."</SheetDescription>
                                        </SheetHeader>
                                        <div class="grid gap-2 py-4">
                                            <Button variant=ButtonVariant::Ghost class="justify-start"><HouseIcon />" Dashboard"</Button>
                                            <Button variant=ButtonVariant::Ghost class="justify-start"><SettingsIcon />" Settings"</Button>
                                            <Button variant=ButtonVariant::Ghost class="justify-start"><UserIcon />" Profile"</Button>
                                        </div>
                                    </SheetContent>
                                </Sheet>

                                // Top
                                <Sheet>
                                    <SheetTrigger>
                                        <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"Top"</Button>
                                    </SheetTrigger>
                                    <SheetContent side=SheetSide::Top>
                                        <SheetHeader>
                                            <SheetTitle>"Notifications"</SheetTitle>
                                            <SheetDescription>"You have 3 unread messages."</SheetDescription>
                                        </SheetHeader>
                                    </SheetContent>
                                </Sheet>

                                // Bottom
                                <Sheet>
                                    <SheetTrigger>
                                        <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"Bottom"</Button>
                                    </SheetTrigger>
                                    <SheetContent side=SheetSide::Bottom>
                                        <SheetHeader>
                                            <SheetTitle>"Cookie Preferences"</SheetTitle>
                                            <SheetDescription>"Manage your cookie settings here."</SheetDescription>
                                        </SheetHeader>
                                        <SheetFooter>
                                            <SheetClose>
                                                <Button variant=ButtonVariant::Outline>"Decline"</Button>
                                            </SheetClose>
                                            <Button>"Accept All"</Button>
                                        </SheetFooter>
                                    </SheetContent>
                                </Sheet>

                                // No close button
                                <Sheet>
                                    <SheetTrigger>
                                        <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"No Close Btn"</Button>
                                    </SheetTrigger>
                                    <SheetContent show_close_button=false>
                                        <SheetHeader>
                                            <SheetTitle>"Terms of Service"</SheetTitle>
                                            <SheetDescription>"Please review before continuing."</SheetDescription>
                                        </SheetHeader>
                                        <SheetFooter>
                                            <SheetClose>
                                                <Button>"I Agree"</Button>
                                            </SheetClose>
                                        </SheetFooter>
                                    </SheetContent>
                                </Sheet>
                            </div>
                        </CardContent>
                    </Card>

                    // ── Popover ──────────────────────────────────
                    <Card class="overflow-visible">
                        <CardHeader>
                            <CardTitle>"Popover"</CardTitle>
                            <CardDescription>"Click-triggered floating panel with form content"</CardDescription>
                        </CardHeader>
                        <CardContent class="flex flex-wrap items-center gap-3">
                            <Popover>
                                <PopoverTrigger>
                                    <Button variant=ButtonVariant::Outline>"Open popover"</Button>
                                </PopoverTrigger>
                                <PopoverContent>
                                    <div class="grid gap-4">
                                        <div class="space-y-2">
                                            <h4 class="font-medium leading-none">"Dimensions"</h4>
                                            <p class="text-sm text-muted-foreground">"Set the dimensions for the layer."</p>
                                        </div>
                                        <div class="grid gap-2">
                                            <div class="grid grid-cols-3 items-center gap-4">
                                                <Label>"Width"</Label>
                                                <Input class="col-span-2 h-8".to_string() placeholder="100%" />
                                            </div>
                                            <div class="grid grid-cols-3 items-center gap-4">
                                                <Label>"Height"</Label>
                                                <Input class="col-span-2 h-8".to_string() placeholder="25px" />
                                            </div>
                                        </div>
                                    </div>
                                </PopoverContent>
                            </Popover>

                            <Popover>
                                <PopoverTrigger>
                                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"Align Start"</Button>
                                </PopoverTrigger>
                                <PopoverContent align=PopoverAlign::Start class="w-60".to_string()>
                                    <p class="text-sm">"This popover is aligned to the start of the trigger."</p>
                                </PopoverContent>
                            </Popover>

                            <Popover>
                                <PopoverTrigger>
                                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"Align End"</Button>
                                </PopoverTrigger>
                                <PopoverContent align=PopoverAlign::End class="w-60".to_string()>
                                    <p class="text-sm">"This popover is aligned to the end of the trigger."</p>
                                </PopoverContent>
                            </Popover>
                        </CardContent>
                    </Card>

                    // ── Command ─────────────────────────────────
                    <Card>
                        <CardHeader>
                            <CardTitle>"Command"</CardTitle>
                            <CardDescription>"Searchable command list with groups and filtering"</CardDescription>
                        </CardHeader>
                        <CardContent>
                            <div class="rounded-lg border">
                                <Command>
                                    <CommandInput placeholder="Type a command or search...".to_string() />
                                    <CommandList>
                                        <CommandEmpty>"No results found."</CommandEmpty>
                                        <CommandGroup heading="Suggestions".to_string()>
                                            <CommandItem value="calendar".to_string()>"Calendar"</CommandItem>
                                            <CommandItem value="search-emoji".to_string()>"Search Emoji"</CommandItem>
                                            <CommandItem value="calculator".to_string()>"Calculator"</CommandItem>
                                        </CommandGroup>
                                        <CommandSeparator />
                                        <CommandGroup heading="Settings".to_string()>
                                            <CommandItem value="profile".to_string()>"Profile"</CommandItem>
                                            <CommandItem value="billing".to_string()>"Billing"</CommandItem>
                                            <CommandItem value="settings".to_string()>"Settings"</CommandItem>
                                        </CommandGroup>
                                    </CommandList>
                                </Command>
                            </div>
                        </CardContent>
                    </Card>

                    // ── Dropdown: Checkbox, Radio, Sub ──────────
                    <Card class="overflow-visible">
                        <CardHeader>
                            <CardTitle>"Dropdown (Extended)"</CardTitle>
                            <CardDescription>"Checkbox items, radio items, and submenus"</CardDescription>
                        </CardHeader>
                        <CardContent class="flex flex-wrap items-center gap-3">
                            <DropdownExtendedDemo />
                        </CardContent>
                    </Card>

                    // ── Tabs ────────────────────────────────────
                    <Card>
                        <CardHeader>
                            <CardTitle>"Tabs"</CardTitle>
                            <CardDescription>"Default variant with content panels"</CardDescription>
                        </CardHeader>
                        <CardContent>
                            <Tabs default_value="account">
                                <TabsList>
                                    <TabsTrigger value="account">"Account"</TabsTrigger>
                                    <TabsTrigger value="password">"Password"</TabsTrigger>
                                    <TabsTrigger value="settings">"Settings"</TabsTrigger>
                                </TabsList>
                                <TabsContent value="account">
                                    <p class="text-sm text-muted-foreground">"Make changes to your account here."</p>
                                </TabsContent>
                                <TabsContent value="password">
                                    <p class="text-sm text-muted-foreground">"Change your password here."</p>
                                </TabsContent>
                                <TabsContent value="settings">
                                    <p class="text-sm text-muted-foreground">"Manage your settings and preferences."</p>
                                </TabsContent>
                            </Tabs>
                        </CardContent>
                    </Card>

                    // ── Tabs: Line Variant ──────────────────────
                    <Card>
                        <CardHeader>
                            <CardTitle>"Tabs (Line)"</CardTitle>
                            <CardDescription>"Line variant styling"</CardDescription>
                        </CardHeader>
                        <CardContent>
                            <Tabs default_value="overview">
                                <TabsList variant=TabsListVariant::Line>
                                    <TabsTrigger value="overview">"Overview"</TabsTrigger>
                                    <TabsTrigger value="analytics">"Analytics"</TabsTrigger>
                                    <TabsTrigger value="reports">"Reports"</TabsTrigger>
                                </TabsList>
                                <TabsContent value="overview">
                                    <p class="text-sm text-muted-foreground">"View your key metrics and dashboard overview."</p>
                                </TabsContent>
                                <TabsContent value="analytics">
                                    <p class="text-sm text-muted-foreground">"Deep dive into your analytics data."</p>
                                </TabsContent>
                                <TabsContent value="reports">
                                    <p class="text-sm text-muted-foreground">"Generate and view reports."</p>
                                </TabsContent>
                            </Tabs>
                        </CardContent>
                    </Card>

                    // ── Tabs: Vertical ──────────────────────────
                    <Card>
                        <CardHeader>
                            <CardTitle>"Tabs (Vertical)"</CardTitle>
                            <CardDescription>"Vertical orientation with arrow keys up/down"</CardDescription>
                        </CardHeader>
                        <CardContent>
                            <Tabs default_value="general" orientation=TabsOrientation::Vertical>
                                <TabsList>
                                    <TabsTrigger value="general">"General"</TabsTrigger>
                                    <TabsTrigger value="security">"Security"</TabsTrigger>
                                    <TabsTrigger value="notifications">"Notifications"</TabsTrigger>
                                </TabsList>
                                <TabsContent value="general">
                                    <p class="text-sm text-muted-foreground">"General account settings."</p>
                                </TabsContent>
                                <TabsContent value="security">
                                    <p class="text-sm text-muted-foreground">"Security and privacy options."</p>
                                </TabsContent>
                                <TabsContent value="notifications">
                                    <p class="text-sm text-muted-foreground">"Notification preferences."</p>
                                </TabsContent>
                            </Tabs>
                        </CardContent>
                    </Card>

                    // ── Tabs: Disabled & Icons ──────────────────
                    <Card>
                        <CardHeader>
                            <CardTitle>"Tabs (Disabled & Icons)"</CardTitle>
                            <CardDescription>"Tabs with icons and a disabled trigger"</CardDescription>
                        </CardHeader>
                        <CardContent>
                            <Tabs default_value="code">
                                <TabsList>
                                    <TabsTrigger value="code">
                                        <SquareTerminalIcon size=14 />
                                        "Code"
                                    </TabsTrigger>
                                    <TabsTrigger value="preview">
                                        <AppWindowMacIcon size=14 />
                                        "Preview"
                                    </TabsTrigger>
                                    <TabsTrigger value="deploy" disabled=true>
                                        <ServerIcon size=14 />
                                        "Deploy"
                                    </TabsTrigger>
                                </TabsList>
                                <TabsContent value="code">
                                    <p class="text-sm text-muted-foreground">"Write and edit your code here."</p>
                                </TabsContent>
                                <TabsContent value="preview">
                                    <p class="text-sm text-muted-foreground">"Preview your changes live."</p>
                                </TabsContent>
                                <TabsContent value="deploy">
                                    <p class="text-sm text-muted-foreground">"Deploy settings (coming soon)."</p>
                                </TabsContent>
                            </Tabs>
                        </CardContent>
                    </Card>

                </div>
            </div>
        </div>
    }
}

#[component]
fn SidebarDemoComponent() -> impl IntoView {
    view! {
        <SidebarProvider default_open=true>
            <Sidebar collapsible=SidebarCollapsible::Icon>
                <SidebarHeader>
                    <SidebarMenu>
                        <SidebarMenuItem>
                            <SidebarMenuButton size=SidebarMenuButtonSize::Lg>
                                <div class="flex aspect-square size-8 items-center justify-center rounded-lg bg-sidebar-primary text-sidebar-primary-foreground">
                                    <SquareTerminalIcon size=16/>
                                </div>
                                <div class="grid flex-1 text-left leading-tight">
                                    <span class="truncate font-semibold">"shadcn"</span>
                                    <span class="truncate text-xs text-sidebar-foreground/70">"m@example.com"</span>
                                </div>
                            </SidebarMenuButton>
                        </SidebarMenuItem>
                    </SidebarMenu>
                </SidebarHeader>
                <SidebarContent>
                    <SidebarGroup>
                        <SidebarGroupLabel>"Platform"</SidebarGroupLabel>
                        <SidebarGroupContent>
                            <SidebarMenu>
                                <SidebarMenuItem>
                                    <SidebarMenuButton is_active=true>
                                        <SquareTerminalIcon/>
                                        <span>"Playground"</span>
                                    </SidebarMenuButton>
                                </SidebarMenuItem>
                                <SidebarMenuItem>
                                    <SidebarMenuButton>
                                        <ClockIcon/>
                                        <span>"History"</span>
                                    </SidebarMenuButton>
                                    <SidebarMenuBadge>"3"</SidebarMenuBadge>
                                </SidebarMenuItem>
                                // ── Collapsible: Models ──────────────
                                <SidebarMenuItem>
                                    <Collapsible default_open=false class="group/collapsible">
                                        <CollapsibleTrigger as_button=false class="flex w-full">
                                            <SidebarMenuButton>
                                                <StarIcon/>
                                                <span>"Models"</span>
                                                <ChevronRightIcon
                                                    class="ml-auto transition-transform group-data-[state=open]/collapsible:rotate-90"
                                                />
                                            </SidebarMenuButton>
                                        </CollapsibleTrigger>
                                        <CollapsibleContent>
                                            <SidebarMenuSub>
                                                <SidebarMenuSubItem>
                                                    <SidebarMenuSubButton>
                                                        "GPT-4o"
                                                    </SidebarMenuSubButton>
                                                </SidebarMenuSubItem>
                                                <SidebarMenuSubItem>
                                                    <SidebarMenuSubButton is_active=true>
                                                        "Claude 3.5"
                                                    </SidebarMenuSubButton>
                                                </SidebarMenuSubItem>
                                                <SidebarMenuSubItem>
                                                    <SidebarMenuSubButton>
                                                        "Gemini 1.5 Pro"
                                                    </SidebarMenuSubButton>
                                                </SidebarMenuSubItem>
                                            </SidebarMenuSub>
                                        </CollapsibleContent>
                                    </Collapsible>
                                </SidebarMenuItem>
                                <SidebarMenuItem>
                                    <SidebarMenuButton>
                                        <SettingsIcon/>
                                        <span>"Settings"</span>
                                    </SidebarMenuButton>
                                </SidebarMenuItem>
                            </SidebarMenu>
                        </SidebarGroupContent>
                    </SidebarGroup>
                    <SidebarSeparator/>
                    <SidebarGroup>
                        <SidebarGroupLabel>"Projects"</SidebarGroupLabel>
                        <SidebarGroupContent>
                            <SidebarMenu>
                                <SidebarMenuItem>
                                    <SidebarMenuButton>
                                        <FolderIcon/>
                                        <span>"Design Engineering"</span>
                                    </SidebarMenuButton>
                                    <DropdownMenu no_anchor=true>
                                        <DropdownMenuTrigger>
                                            <SidebarMenuAction show_on_hover=true>
                                                <EllipsisIcon/>
                                            </SidebarMenuAction>
                                        </DropdownMenuTrigger>
                                        <DropdownMenuContent portal=true side=ContentSide::Right align=ContentAlign::Start class="w-48">
                                            <DropdownMenuItem>
                                                <FolderIcon/>
                                                "View Project"
                                            </DropdownMenuItem>
                                            <DropdownMenuItem>
                                                <ArrowUpRightIcon/>
                                                "Share Project"
                                            </DropdownMenuItem>
                                            <DropdownMenuSeparator/>
                                            <DropdownMenuItem variant=DropdownMenuItemVariant::Destructive>
                                                <Trash2Icon/>
                                                "Delete Project"
                                            </DropdownMenuItem>
                                        </DropdownMenuContent>
                                    </DropdownMenu>
                                </SidebarMenuItem>
                                <SidebarMenuItem>
                                    <SidebarMenuButton>
                                        <FolderIcon/>
                                        <span>"Sales & Marketing"</span>
                                    </SidebarMenuButton>
                                    <DropdownMenu no_anchor=true>
                                        <DropdownMenuTrigger>
                                            <SidebarMenuAction show_on_hover=true>
                                                <EllipsisIcon/>
                                            </SidebarMenuAction>
                                        </DropdownMenuTrigger>
                                        <DropdownMenuContent portal=true side=ContentSide::Right align=ContentAlign::Start class="w-48">
                                            <DropdownMenuItem>
                                                <FolderIcon/>
                                                "View Project"
                                            </DropdownMenuItem>
                                            <DropdownMenuItem>
                                                <ArrowUpRightIcon/>
                                                "Share Project"
                                            </DropdownMenuItem>
                                            <DropdownMenuSeparator/>
                                            <DropdownMenuItem variant=DropdownMenuItemVariant::Destructive>
                                                <Trash2Icon/>
                                                "Delete Project"
                                            </DropdownMenuItem>
                                        </DropdownMenuContent>
                                    </DropdownMenu>
                                </SidebarMenuItem>
                                <SidebarMenuItem>
                                    <SidebarMenuSkeleton show_icon=true/>
                                </SidebarMenuItem>
                            </SidebarMenu>
                        </SidebarGroupContent>
                    </SidebarGroup>
                </SidebarContent>
                <SidebarFooter>
                    <SidebarMenu>
                        <SidebarMenuItem>
                            <SidebarMenuButton size=SidebarMenuButtonSize::Lg>
                                <div class="flex size-8 shrink-0 items-center justify-center rounded-lg bg-muted">
                                    <UserIcon size=16/>
                                </div>
                                <div class="grid flex-1 text-left leading-tight">
                                    <span class="truncate font-semibold">"shadcn"</span>
                                    <span class="truncate text-xs text-sidebar-foreground/70">"m@example.com"</span>
                                </div>
                            </SidebarMenuButton>
                        </SidebarMenuItem>
                    </SidebarMenu>
                </SidebarFooter>
                <SidebarRail/>
            </Sidebar>
            <SidebarInset>
                <header class="flex h-12 shrink-0 items-center gap-2 border-b px-4">
                    <SidebarTrigger class="-ml-1"/>
                    <Separator orientation=leptos_opsis::separator::SeparatorOrientation::Vertical class="mr-2 h-4"/>
                    <Breadcrumb>
                        <BreadcrumbList>
                            <BreadcrumbItem>
                                <BreadcrumbLink href="#">"Platform"</BreadcrumbLink>
                            </BreadcrumbItem>
                            <BreadcrumbSeparator/>
                            <BreadcrumbItem>
                                <BreadcrumbPage>"Playground"</BreadcrumbPage>
                            </BreadcrumbItem>
                        </BreadcrumbList>
                    </Breadcrumb>
                </header>
                <div class="flex flex-1 flex-col gap-4 p-4">
                    <div class="grid auto-rows-min gap-4 md:grid-cols-3">
                        <div class="aspect-video rounded-xl bg-muted/50"/>
                        <div class="aspect-video rounded-xl bg-muted/50"/>
                        <div class="aspect-video rounded-xl bg-muted/50"/>
                    </div>
                    <div class="min-h-[8rem] flex-1 rounded-xl bg-muted/50"/>
                </div>
            </SidebarInset>
        </SidebarProvider>
    }
}

#[component]
fn SelectDemo() -> impl IntoView {
    let fruit = RwSignal::new(String::new());
    let timezone = RwSignal::new("est".to_string());

    view! {
        <div class="flex flex-col gap-4">
            <div class="flex flex-col gap-1.5">
                <Label>"Fruit"</Label>
                <Select value=fruit>
                    <SelectTrigger class="w-full">
                        <SelectValue placeholder="Select a fruit" />
                    </SelectTrigger>
                    <SelectContent>
                        <SelectGroup>
                            <SelectLabel>"Fruits"</SelectLabel>
                            <SelectItem value="apple" text_value="Apple">"Apple"</SelectItem>
                            <SelectItem value="banana" text_value="Banana">"Banana"</SelectItem>
                            <SelectItem value="blueberry" text_value="Blueberry">"Blueberry"</SelectItem>
                            <SelectItem value="grapes" text_value="Grapes">"Grapes"</SelectItem>
                            <SelectItem value="pineapple" text_value="Pineapple">"Pineapple"</SelectItem>
                        </SelectGroup>
                    </SelectContent>
                </Select>
                <p class="text-xs text-muted-foreground">
                    "Selected: " {move || {
                        let v = fruit.get();
                        if v.is_empty() { "none".to_string() } else { v }
                    }}
                </p>
            </div>

            <Separator />

            <div class="flex flex-col gap-1.5">
                <Label>"Timezone (pre-selected)"</Label>
                <Select value=timezone>
                    <SelectTrigger class="w-full">
                        <SelectValue placeholder="Select timezone" />
                    </SelectTrigger>
                    <SelectContent>
                        <SelectGroup>
                            <SelectLabel>"North America"</SelectLabel>
                            <SelectItem value="est" text_value="Eastern (EST)">"Eastern (EST)"</SelectItem>
                            <SelectItem value="cst" text_value="Central (CST)">"Central (CST)"</SelectItem>
                            <SelectItem value="mst" text_value="Mountain (MST)">"Mountain (MST)"</SelectItem>
                            <SelectItem value="pst" text_value="Pacific (PST)">"Pacific (PST)"</SelectItem>
                        </SelectGroup>
                        <SelectSeparator />
                        <SelectGroup>
                            <SelectLabel>"Europe"</SelectLabel>
                            <SelectItem value="gmt" text_value="GMT">"GMT"</SelectItem>
                            <SelectItem value="cet" text_value="Central European (CET)">"Central European (CET)"</SelectItem>
                        </SelectGroup>
                    </SelectContent>
                </Select>
            </div>
        </div>
    }
}

#[component]
fn ProgressDemo() -> impl IntoView {
    let value = RwSignal::new(25.0_f64);

    view! {
        <div class="flex items-center gap-3">
            <Progress value=Signal::derive(move || value.get()) class="flex-1"/>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Xs
                on:click=move |_| {
                    value.update(|v| {
                        *v = if *v >= 100.0 { 0.0 } else { *v + 25.0 };
                    });
                }
            >
                {move || format!("{}%", value.get() as u32)}
            </Button>
        </div>
    }
}

#[component]
fn DropdownExtendedDemo() -> impl IntoView {
    let show_status_bar = RwSignal::new(true);
    let show_activity_bar = RwSignal::new(false);
    let show_panel = RwSignal::new(false);
    let radio_value = RwSignal::new("comfortable".to_string());

    view! {
        // Checkbox items
        <DropdownMenu>
            <DropdownMenuTrigger>
                <Button variant=ButtonVariant::Outline>"Checkbox Items"</Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent align=ContentAlign::Start>
                <DropdownMenuLabel>"Appearance"</DropdownMenuLabel>
                <DropdownMenuSeparator />
                <DropdownMenuCheckboxItem
                    checked=Signal::derive(move || show_status_bar.get())
                    on_checked_change=Callback::new(move |v: bool| show_status_bar.set(v))
                >
                    "Status Bar"
                </DropdownMenuCheckboxItem>
                <DropdownMenuCheckboxItem
                    checked=Signal::derive(move || show_activity_bar.get())
                    on_checked_change=Callback::new(move |v: bool| show_activity_bar.set(v))
                >
                    "Activity Bar"
                </DropdownMenuCheckboxItem>
                <DropdownMenuCheckboxItem
                    checked=Signal::derive(move || show_panel.get())
                    on_checked_change=Callback::new(move |v: bool| show_panel.set(v))
                >
                    "Panel"
                </DropdownMenuCheckboxItem>
            </DropdownMenuContent>
        </DropdownMenu>

        // Radio items
        <DropdownMenu>
            <DropdownMenuTrigger>
                <Button variant=ButtonVariant::Outline>"Radio Items"</Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent align=ContentAlign::Start>
                <DropdownMenuLabel>"Panel Position"</DropdownMenuLabel>
                <DropdownMenuSeparator />
                <DropdownMenuRadioGroup value=radio_value>
                    <DropdownMenuRadioItem value="compact">"Compact"</DropdownMenuRadioItem>
                    <DropdownMenuRadioItem value="comfortable">"Comfortable"</DropdownMenuRadioItem>
                    <DropdownMenuRadioItem value="spacious">"Spacious"</DropdownMenuRadioItem>
                </DropdownMenuRadioGroup>
            </DropdownMenuContent>
        </DropdownMenu>

        // Submenu
        <DropdownMenu>
            <DropdownMenuTrigger>
                <Button variant=ButtonVariant::Outline>"With Submenu"</Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent align=ContentAlign::Start>
                <DropdownMenuItem>"Back"</DropdownMenuItem>
                <DropdownMenuItem>"Forward"</DropdownMenuItem>
                <DropdownMenuSeparator />
                <DropdownMenuSub>
                    <DropdownMenuSubTrigger>"More Tools"</DropdownMenuSubTrigger>
                    <DropdownMenuSubContent>
                        <DropdownMenuItem>"Save Page As…"</DropdownMenuItem>
                        <DropdownMenuItem>"Create Shortcut…"</DropdownMenuItem>
                        <DropdownMenuItem>"Name Window…"</DropdownMenuItem>
                        <DropdownMenuSeparator />
                        <DropdownMenuItem>"Developer Tools"</DropdownMenuItem>
                    </DropdownMenuSubContent>
                </DropdownMenuSub>
                <DropdownMenuSeparator />
                <DropdownMenuItem>
                    "Quit"
                    <DropdownMenuShortcut>"⌘Q"</DropdownMenuShortcut>
                </DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
