//! Proc macros for opsis — compile-time SVG icon generation.
//!
//! Provides `svg_icon!` which reads an SVG file at compile time and expands
//! into an `icon!()` invocation with the extracted inner elements.

use proc_macro::TokenStream;
use proc_macro2::{Ident, Literal, Span, TokenStream as TokenStream2};
use quick_xml::Reader;
use quick_xml::events::Event;
use quote::quote;
use std::path::PathBuf;
use syn::parse::{Parse, ParseStream};
use syn::{LitStr, Token};

/// Input: `MyIconName, "path/to/icon.svg"`
struct SvgIconInput {
    name: Ident,
    path: LitStr,
}

impl Parse for SvgIconInput {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let name: Ident = input.parse()?;
        input.parse::<Token![,]>()?;
        let path: LitStr = input.parse()?;
        Ok(SvgIconInput { name, path })
    }
}

/// Represents a parsed SVG child element (e.g. `<path d="M5 12h14" />`)
struct SvgElement {
    tag: String,
    attrs: Vec<(String, String)>,
}

/// Parse an SVG string and extract the direct children of the root `<svg>`.
fn parse_svg_inner(svg: &str) -> Result<Vec<SvgElement>, String> {
    let mut reader = Reader::from_str(svg);
    let mut elements = Vec::new();
    let mut depth: u32 = 0;

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_string();
                if tag == "svg" {
                    depth = 1;
                    continue;
                }
                if depth == 1 {
                    let attrs = e
                        .attributes()
                        .filter_map(|a| a.ok())
                        .map(|a| {
                            (
                                String::from_utf8_lossy(a.key.as_ref()).to_string(),
                                String::from_utf8_lossy(&a.value).to_string(),
                            )
                        })
                        .collect();
                    elements.push(SvgElement { tag, attrs });
                }
                depth += 1;
            }
            Ok(Event::Empty(e)) if depth == 1 => {
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_string();
                let attrs = e
                    .attributes()
                    .filter_map(|a| a.ok())
                    .map(|a| {
                        (
                            String::from_utf8_lossy(a.key.as_ref()).to_string(),
                            String::from_utf8_lossy(&a.value).to_string(),
                        )
                    })
                    .collect();
                elements.push(SvgElement { tag, attrs });
            }
            Ok(Event::End(_)) => {
                depth = depth.saturating_sub(1);
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(format!("XML parse error: {e}")),
            _ => {}
        }
    }

    if elements.is_empty() {
        return Err("No inner elements found in SVG".to_string());
    }
    Ok(elements)
}

/// Convert parsed SVG elements into Leptos view tokens.
///
/// Each element becomes `<tag attr="val" ... />` in the `view!` syntax.
fn elements_to_tokens(elements: &[SvgElement]) -> TokenStream2 {
    let mut all = TokenStream2::new();

    for el in elements {
        let tag = Ident::new(&el.tag, Span::call_site());

        let attr_tokens: Vec<TokenStream2> = el
            .attrs
            .iter()
            .map(|(k, v)| {
                let val = Literal::string(v);
                // Attributes with hyphens need to use Leptos's attr: syntax
                if k.contains('-') {
                    let key = Literal::string(k);
                    quote! { attr:#key=#val }
                } else {
                    let key = Ident::new(k, Span::call_site());
                    quote! { #key=#val }
                }
            })
            .collect();

        all.extend(quote! {
            <#tag #(#attr_tokens)* />
        });
    }

    all
}

/// Read an SVG file at compile time and generate a Leptos icon component.
///
/// # Usage
///
/// ```rust,ignore
/// use leptos_opsis::svg_icon;
///
/// svg_icon!(MyCustomIcon, "assets/icons/custom.svg");
///
/// // Use like any built-in icon:
/// view! { <MyCustomIcon size=24 class="text-primary"/> }
/// ```
///
/// The path is resolved relative to the consuming crate's `CARGO_MANIFEST_DIR`.
/// The generated component has the same props as all opsis icons: `size`, `class`,
/// `stroke`, `stroke_width`, `absolute_stroke_width`.
#[proc_macro]
pub fn svg_icon(input: TokenStream) -> TokenStream {
    let SvgIconInput { name, path } = syn::parse_macro_input!(input as SvgIconInput);

    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_else(|_| ".".to_string());
    let svg_path = PathBuf::from(&manifest_dir).join(path.value());

    let svg_content = match std::fs::read_to_string(&svg_path) {
        Ok(c) => c,
        Err(e) => {
            return syn::Error::new(
                path.span(),
                format!("Cannot read {}: {e}", svg_path.display()),
            )
            .to_compile_error()
            .into();
        }
    };

    let elements = match parse_svg_inner(&svg_content) {
        Ok(e) => e,
        Err(e) => {
            return syn::Error::new(path.span(), e).to_compile_error().into();
        }
    };

    let inner_tokens = elements_to_tokens(&elements);
    let path_str = svg_path.to_string_lossy().to_string();
    let path_lit = Literal::string(&path_str);

    let expanded = quote! {
        // Track the SVG file so Cargo recompiles when it changes
        const _: &str = include_str!(#path_lit);

        #[::leptos::prelude::component]
        pub fn #name(
            #[prop(default = 16)] size: u16,
            #[prop(optional, into)] class: String,
            #[prop(default = "currentColor".into(), into)] stroke: String,
            #[prop(default = 2.0)] stroke_width: f64,
            #[prop(optional)] absolute_stroke_width: bool,
        ) -> impl ::leptos::prelude::IntoView {
            ::leptos::prelude::view! {
                <::leptos_opsis::icons::Icon
                    size=size
                    class=class
                    stroke=stroke
                    stroke_width=stroke_width
                    absolute_stroke_width=absolute_stroke_width
                >
                    #inner_tokens
                </::leptos_opsis::icons::Icon>
            }
        }
    };

    expanded.into()
}
