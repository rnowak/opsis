/// Allocate a DOM ID for ARIA relationships.
///
/// - `explicit` always wins, so consumers can pin IDs.
/// - On the server, IDs come from a process-wide counter (`{prefix}-s{n}`),
///   unique within every rendered document.
/// - In the browser, IDs come from a per-thread counter (`{prefix}-c{n}`);
///   the different prefix means they never collide with server IDs.
///
/// Server and browser IDs are **not** expected to match: server render
/// order differs from hydration order (suspense content is rendered when its
/// data resolves on the server, but inline while hydrating). Components whose
/// client code pairs an ID with server-rendered markup must adopt the
/// rendered ID with [`adopt_rendered_id`] once the element is mounted.
///
/// Never draw IDs from Leptos's `SharedContext::next_id()`: resources and
/// suspense boundaries number themselves from that counter during hydration,
/// so consuming it here shifts their IDs and breaks hydration.
pub fn use_id(prefix: &str, explicit: Option<&str>) -> String {
    if let Some(id) = explicit.filter(|s| !s.is_empty()) {
        return id.to_string();
    }
    format!("{prefix}-{}", next_id())
}

#[cfg(feature = "ssr")]
fn next_id() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static SERVER_COUNTER: AtomicU64 = AtomicU64::new(0);
    format!("s{}", SERVER_COUNTER.fetch_add(1, Ordering::Relaxed))
}

#[cfg(not(feature = "ssr"))]
fn next_id() -> String {
    use std::cell::Cell;
    thread_local! {
        static CLIENT_COUNTER: Cell<u64> = const { Cell::new(0) };
    }
    let n = CLIENT_COUNTER.with(|c| {
        let n = c.get();
        c.set(n + 1);
        n
    });
    format!("c{n}")
}

/// Adopt the ID that server-rendered markup carries in `attr` (when it differs
/// from the locally allocated one) and return the ID now in effect.
///
/// Call it from a client effect once the element is mounted, before client
/// code pairs the ID with other elements (`aria-describedby`, selectors, …).
#[cfg(feature = "hydrate")]
pub fn adopt_rendered_id(
    el: &web_sys::Element,
    attr: &str,
    id: leptos::prelude::StoredValue<String>,
) -> String {
    use leptos::prelude::{GetValue, SetValue};
    let current = id.get_value();
    match el.get_attribute(attr).filter(|v| !v.is_empty()) {
        Some(rendered) if rendered != current => {
            id.set_value(rendered.clone());
            rendered
        }
        _ => current,
    }
}
