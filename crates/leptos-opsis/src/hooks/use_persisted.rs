use leptos::prelude::*;

/// Create an `RwSignal<bool>` backed by `localStorage`.
///
/// On the client, the signal is initialized **synchronously** from the stored
/// value (falling back to `default` when no value exists) and an `Effect`
/// persists every change back to `localStorage`.
///
/// On the server (SSR), the signal is initialized to `false` (closed) so
/// that server-rendered HTML never commits to a potentially-wrong open state.
/// The client corrects it before the first paint.
///
/// ```rust,ignore
/// let open = use_persisted_bool("sidebar.infra.open", true);
/// // Use it like any signal — reads/writes automatically persist.
/// ```
#[allow(unused_variables)]
pub fn use_persisted_bool(key: &'static str, default: bool) -> RwSignal<bool> {
    // SSR: always start closed to avoid flash when hydration corrects state.
    // Hydrate: read localStorage synchronously for the true initial value.
    #[cfg(not(feature = "hydrate"))]
    let signal = RwSignal::new(false);

    #[cfg(feature = "hydrate")]
    let signal = {
        let initial = web_sys::window()
            .and_then(|w| w.local_storage().ok().flatten())
            .and_then(|s| s.get_item(key).ok().flatten())
            .map(|v| match v.as_str() {
                "true" | "1" => true,
                "false" | "0" => false,
                _ => default,
            })
            .unwrap_or(default);
        RwSignal::new(initial)
    };

    #[cfg(feature = "hydrate")]
    {
        use leptos::prelude::Effect;

        // Persist on every change.
        Effect::new(move |_| {
            let val = signal.get();
            if let Some(window) = web_sys::window()
                && let Ok(Some(storage)) = window.local_storage()
            {
                let _ = storage.set_item(key, if val { "true" } else { "false" });
            }
        });
    }

    signal
}
