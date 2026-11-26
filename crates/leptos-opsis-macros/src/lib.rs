//! Proc macros for opsis — compile-time SVG icon generation.
//!
//! Provides `svg_icon!` which reads an SVG file at compile time and expands
//! into an `icon!()` invocation with the extracted inner elements.

use proc_macro::TokenStream;
use proc_macro2::{Ident, Literal, TokenStream as TokenStream2};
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

/// A node of the parsed SVG tree.
#[derive(Debug, PartialEq)]
enum Node {
    Element {
        name: String,
        attrs: Vec<(String, String)>,
        children: Vec<Node>,
    },
    Text(String),
}

/// A parsed SVG document: the root's attributes plus its content tree.
#[derive(Debug)]
struct ParsedSvg {
    root_attrs: Vec<(String, String)>,
    children: Vec<Node>,
}

fn xml_escape(s: &str, out: &mut String) {
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            c => out.push(c),
        }
    }
}

fn serialize(nodes: &[Node], out: &mut String) {
    for node in nodes {
        match node {
            Node::Text(t) => xml_escape(t, out),
            Node::Element {
                name,
                attrs,
                children,
            } => {
                out.push('<');
                out.push_str(name);
                for (k, v) in attrs {
                    out.push(' ');
                    out.push_str(k);
                    out.push_str("=\"");
                    xml_escape(v, out);
                    out.push('"');
                }
                if children.is_empty() {
                    out.push_str("/>");
                } else {
                    out.push('>');
                    serialize(children, out);
                    out.push_str("</");
                    out.push_str(name);
                    out.push('>');
                }
            }
        }
    }
}

fn read_attrs(e: &quick_xml::events::BytesStart<'_>) -> Result<Vec<(String, String)>, String> {
    let mut attrs = Vec::new();
    for a in e.attributes() {
        let a = a.map_err(|err| format!("Malformed attribute: {err}"))?;
        let key = std::str::from_utf8(a.key.as_ref())
            .map_err(|err| format!("Invalid attribute name: {err}"))?
            .to_string();
        let value = a
            .unescape_value()
            .map_err(|err| format!("Invalid value for attribute `{key}`: {err}"))?
            .into_owned();
        attrs.push((key, value));
    }
    Ok(attrs)
}

fn element_name(e: &quick_xml::events::BytesStart<'_>) -> Result<String, String> {
    std::str::from_utf8(e.name().as_ref())
        .map(str::to_string)
        .map_err(|err| format!("Invalid element name: {err}"))
}

/// Reject constructs that can execute script once the markup is injected.
fn check_safe(name: &str, attrs: &[(String, String)]) -> Result<(), String> {
    if name.eq_ignore_ascii_case("script") || name.eq_ignore_ascii_case("foreignObject") {
        return Err(format!("<{name}> is not supported in svg_icon!"));
    }
    for (k, v) in attrs {
        let local = k.rsplit(':').next().unwrap_or(k);
        if local.len() > 2 && local[..2].eq_ignore_ascii_case("on") {
            return Err(format!("Event handler attribute `{k}` is not supported"));
        }
        if local == "href"
            && v.trim_start()
                .to_ascii_lowercase()
                .starts_with("javascript:")
        {
            return Err("`javascript:` URLs are not supported".to_string());
        }
    }
    Ok(())
}

type Open = (String, Vec<(String, String)>, Vec<Node>);

/// Parse an SVG document into its root attributes and a recursive node tree.
fn parse_svg(svg: &str) -> Result<ParsedSvg, String> {
    let mut reader = Reader::from_str(svg);
    let mut stack: Vec<Open> = Vec::new();
    let mut finished: Option<ParsedSvg> = None;

    loop {
        let event = reader
            .read_event()
            .map_err(|e| format!("XML parse error at byte {}: {e}", reader.error_position()))?;
        match event {
            Event::Start(e) => {
                if finished.is_some() {
                    return Err("Content after the root </svg>".to_string());
                }
                let name = element_name(&e)?;
                let attrs = read_attrs(&e)?;
                if stack.is_empty() {
                    if name != "svg" {
                        return Err(format!("Root element must be <svg>, found <{name}>"));
                    }
                } else {
                    check_safe(&name, &attrs)?;
                }
                stack.push((name, attrs, Vec::new()));
            }
            Event::Empty(e) => {
                if finished.is_some() {
                    return Err("Content after the root </svg>".to_string());
                }
                let name = element_name(&e)?;
                let attrs = read_attrs(&e)?;
                match stack.last_mut() {
                    Some((_, _, children)) => {
                        check_safe(&name, &attrs)?;
                        children.push(Node::Element {
                            name,
                            attrs,
                            children: Vec::new(),
                        });
                    }
                    None => {
                        if name != "svg" {
                            return Err(format!("Root element must be <svg>, found <{name}>"));
                        }
                        finished = Some(ParsedSvg {
                            root_attrs: attrs,
                            children: Vec::new(),
                        });
                    }
                }
            }
            Event::End(_) => {
                let (name, attrs, children) =
                    stack.pop().ok_or("Unexpected closing tag".to_string())?;
                match stack.last_mut() {
                    Some((_, _, parent)) => parent.push(Node::Element {
                        name,
                        attrs,
                        children,
                    }),
                    None => {
                        finished = Some(ParsedSvg {
                            root_attrs: attrs,
                            children,
                        })
                    }
                }
            }
            Event::Text(t) => {
                let text = t
                    .unescape()
                    .map_err(|e| format!("Invalid text content: {e}"))?;
                if let Some((_, _, children)) = stack.last_mut()
                    && !text.trim().is_empty()
                {
                    children.push(Node::Text(text.into_owned()));
                }
            }
            Event::CData(c) => {
                let text = String::from_utf8_lossy(&c.into_inner()).into_owned();
                if let Some((_, _, children)) = stack.last_mut() {
                    children.push(Node::Text(text));
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }

    if let Some((name, _, _)) = stack.last() {
        return Err(format!("Unclosed element <{name}>"));
    }
    let parsed = finished.ok_or("No <svg> element found".to_string())?;
    if parsed.children.is_empty() {
        return Err("No inner elements found in SVG".to_string());
    }
    Ok(parsed)
}

/// Root attributes that carry no drawing semantics for the generated component.
const DROPPED_ROOT_ATTRS: &[&str] = &[
    "xmlns",
    "width",
    "height",
    "class",
    "id",
    "version",
    "xml:space",
    "xmlns:xlink",
    "xmlns:svg",
    "aria-hidden",
    "role",
];
const PASSTHROUGH_ROOT_ATTRS: &[&str] = &[
    "fill-rule",
    "clip-rule",
    "stroke-miterlimit",
    "preserveAspectRatio",
];

/// Root drawing attributes resolved against the Lucide defaults.
struct RootSemantics {
    view_box: String,
    fill: String,
    stroke: String,
    stroke_width: f64,
    linecap: String,
    linejoin: String,
    extra: Vec<(String, String)>,
}

fn root_semantics(attrs: &[(String, String)]) -> Result<RootSemantics, String> {
    let mut r = RootSemantics {
        view_box: "0 0 24 24".into(),
        fill: "none".into(),
        stroke: "currentColor".into(),
        stroke_width: 2.0,
        linecap: "round".into(),
        linejoin: "round".into(),
        extra: Vec::new(),
    };
    for (k, v) in attrs {
        match k.as_str() {
            "viewBox" => r.view_box = v.clone(),
            "fill" => r.fill = v.clone(),
            "stroke" => r.stroke = v.clone(),
            "stroke-width" => {
                r.stroke_width = v
                    .trim()
                    .parse()
                    .map_err(|_| format!("Unsupported stroke-width `{v}` on <svg>"))?;
            }
            "stroke-linecap" => r.linecap = v.clone(),
            "stroke-linejoin" => r.linejoin = v.clone(),
            k if PASSTHROUGH_ROOT_ATTRS.contains(&k) => r.extra.push((k.to_string(), v.clone())),
            k if DROPPED_ROOT_ATTRS.contains(&k) => {}
            other => return Err(format!("Unsupported attribute `{other}` on <svg>")),
        }
    }
    Ok(r)
}

fn extra_attr(r: &RootSemantics, name: &str) -> TokenStream2 {
    match r.extra.iter().find(|(k, _)| k == name) {
        Some((_, v)) => {
            let lit = Literal::string(v);
            quote! { Some(#lit) }
        }
        None => quote! { None::<&'static str> },
    }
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

    let fail = |e: String| -> TokenStream {
        syn::Error::new(path.span(), format!("{}: {e}", path.value()))
            .to_compile_error()
            .into()
    };
    let parsed = match parse_svg(&svg_content) {
        Ok(p) => p,
        Err(e) => return fail(e),
    };
    let root = match root_semantics(&parsed.root_attrs) {
        Ok(r) => r,
        Err(e) => return fail(e),
    };

    let mut inner = String::new();
    serialize(&parsed.children, &mut inner);
    let inner_lit = Literal::string(&inner);
    let view_box = Literal::string(&root.view_box);
    let fill = Literal::string(&root.fill);
    let stroke_default = Literal::string(&root.stroke);
    let stroke_width_default = Literal::f64_suffixed(root.stroke_width);
    let linecap = Literal::string(&root.linecap);
    let linejoin = Literal::string(&root.linejoin);
    let fill_rule = extra_attr(&root, "fill-rule");
    let clip_rule = extra_attr(&root, "clip-rule");
    let miter = extra_attr(&root, "stroke-miterlimit");
    let par = extra_attr(&root, "preserveAspectRatio");
    let path_str = svg_path.to_string_lossy().to_string();
    let path_lit = Literal::string(&path_str);

    let expanded = quote! {
        // Track the SVG file so Cargo recompiles when it changes
        const _: &str = include_str!(#path_lit);

        #[::leptos::prelude::component]
        pub fn #name(
            #[prop(default = 16)] size: u16,
            #[prop(optional, into)] class: String,
            #[prop(default = #stroke_default.into(), into)] stroke: String,
            #[prop(default = #stroke_width_default)] stroke_width: f64,
            #[prop(optional)] absolute_stroke_width: bool,
        ) -> impl ::leptos::prelude::IntoView {
            let sw = if absolute_stroke_width {
                stroke_width * 24.0 / size as f64
            } else {
                stroke_width
            };
            ::leptos::prelude::view! {
                <svg
                    xmlns="http://www.w3.org/2000/svg"
                    width=size
                    height=size
                    viewBox=#view_box
                    fill=#fill
                    stroke=stroke
                    stroke-width=sw
                    stroke-linecap=#linecap
                    stroke-linejoin=#linejoin
                    fill-rule={#fill_rule}
                    clip-rule={#clip_rule}
                    stroke-miterlimit={#miter}
                    preserveAspectRatio={#par}
                    class=class
                    aria-hidden="true"
                >
                    <g inner_html=#inner_lit />
                </svg>
            }
        }
    };

    expanded.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(svg: &str) -> String {
        let parsed = parse_svg(svg).unwrap();
        let mut out = String::new();
        serialize(&parsed.children, &mut out);
        out
    }

    #[test]
    fn preserves_nested_structure_namespaces_and_text() {
        let out = render(
            r##"<svg viewBox="0 0 32 32"><defs><linearGradient id="a"><stop offset="0"/></linearGradient></defs><g transform="rotate(45)"><use xlink:href="#a"/><text>a &amp; b</text></g></svg>"##,
        );
        assert_eq!(
            out,
            r##"<defs><linearGradient id="a"><stop offset="0"/></linearGradient></defs><g transform="rotate(45)"><use xlink:href="#a"/><text>a &amp; b</text></g>"##
        );
    }

    #[test]
    fn escapes_attribute_values() {
        let out = render(r#"<svg><path d="M0 0" data-x="&quot;&lt;"/></svg>"#);
        assert_eq!(out, r#"<path d="M0 0" data-x="&quot;&lt;"/>"#);
    }

    #[test]
    fn keeps_root_semantics() {
        let parsed = parse_svg(
            r##"<svg viewBox="0 0 16 16" fill="#000" stroke-width="1.5" fill-rule="evenodd"><path d="M0 0"/></svg>"##,
        )
        .unwrap();
        let r = root_semantics(&parsed.root_attrs).unwrap();
        assert_eq!(r.view_box, "0 0 16 16");
        assert_eq!(r.fill, "#000");
        assert_eq!(r.stroke_width, 1.5);
        assert_eq!(
            r.extra,
            vec![("fill-rule".to_string(), "evenodd".to_string())]
        );
    }

    #[test]
    fn reports_errors() {
        assert!(parse_svg("<svg><path></svg>").is_err());
        assert!(parse_svg("<svg><path d=x/></svg>").is_err());
        assert!(parse_svg("<svg></svg>").is_err());
        assert!(parse_svg("<svg><script/></svg>").is_err());
        assert!(parse_svg(r#"<svg><path onclick="x"/></svg>"#).is_err());
        assert!(parse_svg("<svg><g>").is_err());
        let p = parse_svg(r#"<svg bogus="1"><path/></svg>"#).unwrap();
        assert!(root_semantics(&p.root_attrs).is_err());
    }
}
