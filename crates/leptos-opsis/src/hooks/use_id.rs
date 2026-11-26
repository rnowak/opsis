use std::cell::Cell;

thread_local! {
    static CLIENT_COUNTER: Cell<u64> = const { Cell::new(0) };
    static SAW_HYDRATION: Cell<bool> = const { Cell::new(false) };
}

/// Allocate a DOM ID for ARIA relationships.
///
/// - `explicit` always wins, so consumers can pin IDs where render order
///   differs between server and client.
/// - On the server, and while the client hydrates server markup, IDs come
///   from the request-scoped shared context (`o{n}`), which matches between
///   both sides as long as components render in the same order.
/// - In client-only roots, and for components created after hydration,
///   IDs come from a per-thread counter (`c{n}`); they can never collide
///   with server-allocated IDs because of the different prefix.
///
/// Never use a process-global counter for IDs that reach server HTML.
pub fn use_id(prefix: &str, explicit: Option<&str>) -> String {
    if let Some(id) = explicit.filter(|s| !s.is_empty()) {
        return id.to_string();
    }

    #[cfg(any(feature = "ssr", feature = "hydrate"))]
    if let Some(sc) = leptos::reactive::owner::Owner::current_shared_context() {
        let on_server = !sc.is_browser();
        if on_server || sc.during_hydration() {
            SAW_HYDRATION.with(|s| s.set(true));
        }
        if on_server || SAW_HYDRATION.with(|s| s.get()) {
            return format!("{prefix}-o{}", sc.next_id().into_inner());
        }
    }

    let n = CLIENT_COUNTER.with(|c| {
        let n = c.get();
        c.set(n + 1);
        n
    });
    format!("{prefix}-c{n}")
}
