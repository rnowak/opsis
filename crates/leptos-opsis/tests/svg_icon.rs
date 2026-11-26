//! Compile fixture: nested groups, `defs`/`use`, namespaced attributes, text and
//! a non-24 viewBox must expand into a valid component. Serialization and root
//! semantics are covered by the `leptos-opsis-macros` unit tests; rendering needs
//! the `ssr` feature.
#![cfg(feature = "svg-icons")]

use leptos::prelude::*;
use leptos_opsis::svg_icon;

svg_icon!(ComplexIcon, "tests/fixtures/complex.svg");

#[test]
fn complex_icon_builds() {
    let owner = Owner::new();
    owner.with(|| {
        let _ = view! { <ComplexIcon size=20 stroke_width=1.5 class="x" /> };
    });
}
