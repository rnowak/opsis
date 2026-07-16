# Leptos Book — Full Chapter Index

Source: https://book.leptos.dev/

## 1. Introduction
## 2. Getting Started
  - Hello World! Getting Set up for Leptos CSR Development
  - Leptos Developer Experience Improvements
  - The Leptos Community and leptos-* Crates

## 3. Part 1: Building User Interfaces
  - 3.1. [A Basic Component](https://book.leptos.dev/view/01_basic_component.html) — `#[component]`, `signal()`, `view!` macro, text in quotes, reactive `{signal}` vs static `{signal.get()}`
  - 3.2. [Dynamic Attributes](https://book.leptos.dev/view/02_dynamic_attributes.html) — `class:name=bool_fn`, `style:prop=fn`, derived signals as closures
  - 3.3. [Components and Props](https://book.leptos.dev/view/03_components.html) — `#[prop(optional)]`, `#[prop(into)]`, `Signal<T>`, generic props, doc comments, attribute spreading `{..}`
  - 3.4. [Iteration](https://book.leptos.dev/view/04_iteration.html) — `Vec<_>` + `.collect_view()` for static, `<For/>` for dynamic keyed lists
  - 3.5. [Iterating over More Complex Data](https://book.leptos.dev/view/04b_iteration.html) — Nested signals, `Memo`, `<ForEnumerate/>`, `Store` derive macro
  - 3.6. [Forms and Inputs](https://book.leptos.dev/view/05_forms.html) — `prop:value`, `on:input:target=`, `bind:value`, `NodeRef<html::Input>`, controlled vs uncontrolled
  - 3.7. [Control Flow](https://book.leptos.dev/view/06_control_flow.html) — `if`/`match`/`Option<T>` in views, `<Show when= fallback=>`, `.into_any()`, `Either`
  - 3.8. [Error Handling](https://book.leptos.dev/view/07_errors.html) — `Result<T, E>` rendering, `<ErrorBoundary fallback=|errors|>`
  - 3.9. [Parent-Child Communication](https://book.leptos.dev/view/08_parent_child.html) — `WriteSignal` prop, callbacks, `on:` event listeners on components, `provide_context`/`use_context`
  - 3.10. [Passing Children to Components](https://book.leptos.dev/view/09_component_children.html) — `Children`, render props, `ChildrenFn`/`ChildrenMut`/`ChildrenFragment`, `#[slot]` macro
  - 3.11. [No Macros: The View Builder Syntax](https://book.leptos.dev/view/builder.html) — `p()`, `.child()`, `.attr()`, `.on()`, `ShowProps::builder()`

## 4. Reactivity
  - [Working with Signals](https://book.leptos.dev/reactivity/working_with_signals.html) — `.get()`, `.set()`, `.read()`, `.write()`, `.with()`, `.update()`, `RwSignal`, local signals, `Memo`
  - [Responding to Changes with Effects](https://book.leptos.dev/reactivity/14_create_effect.html) — `Effect::new`, auto-tracking, `Effect::watch()`
  - [Interlude: Reactivity and Functions](https://book.leptos.dev/reactivity/interlude_functions.html) — Components are setup functions (run once), values must be functions to be reactive

## 5. Testing Your Components
  - Business logic tests, `wasm-bindgen-test`, Playwright, Cucumber/Gherkin

## 6. Working with async
  - [Loading Data with Resources](https://book.leptos.dev/async/10_resources.html) — `Resource::new`, `LocalResource`, `OnceResource`
  - [Suspense](https://book.leptos.dev/async/11_suspense.html) — `<Suspense fallback=>`, `Suspend::new`
  - [Transition](https://book.leptos.dev/async/12_transition.html) — `<Transition/>` keeps old data while loading
  - [Mutating Data with Actions](https://book.leptos.dev/async/13_actions.html) — `Action`, `.dispatch()`, `.pending()`, `.value()`

## 7. Projecting Children
  - `StoredValue` for passing children through multiple `<Show/>` layers

## 8. Global State Management
  - URL as state, `provide_context` for signals, `Store` + `#[derive(Store)]` for reactive struct fields

## 9. Routing
  - [Defining Routes](https://book.leptos.dev/router/16_routes.html) — `<Router>`, `<Routes>`, `<Route path= view=>`
  - [Nested Routing](https://book.leptos.dev/router/17_nested_routing.html) — `<ParentRoute>`, `<Outlet/>`
  - [Params and Queries](https://book.leptos.dev/router/18_params_and_queries.html) — `#[derive(Params)]`, `use_params`, `use_query_map`
  - [The A Component](https://book.leptos.dev/router/19_a.html) — `<A href=>`, `aria-current`, `use_navigate()`
  - [The Form Component](https://book.leptos.dev/router/20_form.html) — `<Form method="GET">`, client-side form navigation

## 10. Interlude: Styling
  - Plain CSS, TailwindCSS, Stylance, Styled

## 11. Metadata
  - `<Title/>`, `<Link/>`, `<Stylesheet/>`, `<Style/>`, `<Meta/>` from `leptos_meta`

## 12. Integrating with JavaScript
  - `wasm-bindgen`, `web_sys`, `NodeRef`, `HtmlElement`

## 13. Part 2: Server Side Rendering
  - cargo-leptos, Life of a Page Load, SSR Modes (sync, async, in-order streaming, out-of-order streaming)
  - Hydration bugs, Server Functions (`#[server]`), Extractors, Responses/Redirects

## 14. Progressive Enhancement
  - `<ActionForm/>`, graceful degradation, `SsrMode::PartiallyBlocked`

## 15. Deployment
  - CSR: GitHub Pages, Vercel, Spin, Netlify
  - SSR: Containerfile, Fly.io, Railway, Deno/Cloudflare Workers, Shuttle

## 16. Optimizing WASM Binary Size
  - Release profile, `wasm-opt`, compression, `build-std`, code splitting with `#[lazy]` and `#[lazy_route]`

## 17. Guide: Islands
  - `#[island]` macro, server children, context between islands, `<leptos-island>`

## 18. Appendices
  - How the Reactive System Works (reactive graph, signals → memos → effects)
  - The Life Cycle of a Signal (ownership, decision tree vs component tree, disposal)
