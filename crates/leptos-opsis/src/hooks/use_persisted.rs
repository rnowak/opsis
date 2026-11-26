use leptos::prelude::*;

/// Create an `RwSignal<bool>` backed by `localStorage`.
///
/// The signal starts at `default` on the server **and** during the first
/// client render, so SSR markup and hydration always agree. After mount, a
/// stored value (if any) replaces it, and later changes are written back.
/// The default is never persisted on its own, and blocked or malformed
/// storage is ignored.
///
/// ```rust,ignore
/// let open = use_persisted_bool("sidebar.infra.open", true);
/// // Use it like any signal — reads/writes automatically persist.
/// ```
#[allow(unused_variables)]
pub fn use_persisted_bool(key: &'static str, default: bool) -> RwSignal<bool> {
    let signal = RwSignal::new(default);

    #[cfg(feature = "hydrate")]
    {
        use leptos::prelude::Effect;

        let storage = || web_sys::window().and_then(|w| w.local_storage().ok().flatten());

        // Restore after mount.
        Effect::new(move |_| {
            let stored = storage()
                .and_then(|s| s.get_item(key).ok().flatten())
                .and_then(|v| match v.as_str() {
                    "true" | "1" => Some(true),
                    "false" | "0" => Some(false),
                    _ => None,
                });
            if let Some(v) = stored {
                let _ = signal.try_set(v);
            }
        });

        // Persist changes, skipping the initial run so the default is never stored.
        Effect::new(move |prev: Option<()>| {
            let val = signal.get();
            if prev.is_some()
                && let Some(storage) = storage()
            {
                let _ = storage.set_item(key, if val { "true" } else { "false" });
            }
        });
    }

    signal
}
