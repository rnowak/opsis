//! Floating positioning utility for overlay content.
//!
//! Computes `position:fixed` style strings to position floating content
//! relative to a trigger element, with automatic viewport-edge detection,
//! flip behavior, and cross-axis viewport clamping.
//!
//! ## Design decisions (3c investigation)
//!
//! - **CSS Anchor Positioning**: Not viable — Firefox/Safari lack support.
//! - **floating-ui (JS)**: Adds JS dependency; unsuitable for pure-Rust lib.
//! - **Pure Rust via getBoundingClientRect**: Already working, just needed
//!   extraction into a reusable utility. This is that extraction.

use leptos::prelude::*;
use leptos::web_sys;

/// Side the floating content opens from, relative to the trigger.
#[derive(Default, Clone, Copy, PartialEq)]
pub enum FloatingSide {
    #[default]
    Bottom,
    Top,
    Left,
    Right,
}

/// Alignment of the floating content along the cross-axis.
#[derive(Default, Clone, Copy, PartialEq)]
pub enum FloatingAlign {
    #[default]
    Start,
    Center,
    End,
}

/// Options for computing floating position.
pub struct FloatingOptions {
    /// Preferred side (will flip if insufficient space).
    pub side: FloatingSide,
    /// Alignment along the cross axis.
    pub align: FloatingAlign,
    /// Gap between trigger and content in pixels.
    pub gap: f64,
    /// Minimum space required before flipping (px).
    pub flip_threshold: f64,
    /// Whether to match the trigger's width.
    pub match_width: bool,
    /// Minimum padding from viewport/containing-block edge (px).
    /// Prevents content from touching/overflowing the edge.
    pub viewport_padding: f64,
}

impl Default for FloatingOptions {
    fn default() -> Self {
        Self {
            side: FloatingSide::Bottom,
            align: FloatingAlign::Start,
            gap: 4.0,
            flip_threshold: 120.0,
            match_width: true,
            viewport_padding: 8.0,
        }
    }
}

/// Result of floating position calculation.
pub struct FloatingResult {
    /// CSS style string to apply (e.g., "position:fixed;top:100px;left:50px;...")
    pub style: String,
    /// The actual side used (may differ from requested if flipped).
    pub actual_side: FloatingSide,
}

/// Compute a fixed-position style string for floating content.
///
/// Handles the CSS gotcha where `position: fixed` becomes relative to an
/// ancestor with `transform`, `perspective`, or `filter` (creating a new
/// containing block). Detects such ancestors and adjusts coordinates.
///
/// Cross-axis positioning uses CSS `max()`/`min()` to clamp the content
/// within the viewport/containing-block boundaries (minus `viewport_padding`).
///
/// Returns an empty-style result if the trigger element isn't available.
///
/// # Arguments
/// * `trigger` - The trigger/anchor element.
/// * `opts` - Positioning options (side, align, gap, flip threshold).
pub fn compute_floating_position(
    trigger: &web_sys::HtmlElement,
    opts: &FloatingOptions,
) -> FloatingResult {
    let rect = trigger.get_bounding_client_rect();
    let gap = opts.gap;
    let pad = opts.viewport_padding;

    let window = web_sys::window().unwrap();
    let vw = window
        .inner_width()
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(1200.0);
    let vh = window
        .inner_height()
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(800.0);

    // Detect containing block created by a transformed/filtered ancestor.
    // position:fixed is relative to this block, not the viewport.
    let (cb_top, cb_left, cb_width, cb_height) =
        find_containing_block(trigger).unwrap_or((0.0, 0.0, vw, vh));

    // Trigger rect in containing-block coordinates
    let t_left = rect.left() - cb_left;
    let t_right = rect.right() - cb_left;
    let t_top = rect.top() - cb_top;
    let t_bottom = rect.bottom() - cb_top;
    let t_width = rect.width();
    let t_height = rect.height();

    let space_below = cb_height - t_bottom - gap;
    let space_above = t_top - gap;
    let space_right = cb_width - t_right - gap;
    let space_left = t_left - gap;

    let width_style = if opts.match_width {
        format!("min-width:{t_width}px;")
    } else {
        String::new()
    };

    // Maximum extent for content (to prevent overflow beyond cb boundaries)
    let max_w = cb_width - 2.0 * pad;

    match opts.side {
        FloatingSide::Bottom | FloatingSide::Top => {
            let (actual_side, top_style, max_h) =
                if opts.side == FloatingSide::Bottom && space_below >= opts.flip_threshold {
                    let top = t_bottom + gap;
                    (
                        FloatingSide::Bottom,
                        format!("top:{top}px;"),
                        space_below - pad,
                    )
                } else if opts.side == FloatingSide::Top && space_above >= opts.flip_threshold {
                    let bottom = cb_height - t_top + gap;
                    (
                        FloatingSide::Top,
                        format!("bottom:{bottom}px;"),
                        space_above - pad,
                    )
                } else if space_below >= space_above {
                    let top = t_bottom + gap;
                    (
                        FloatingSide::Bottom,
                        format!("top:{top}px;"),
                        space_below - pad,
                    )
                } else {
                    let bottom = cb_height - t_top + gap;
                    (
                        FloatingSide::Top,
                        format!("bottom:{bottom}px;"),
                        space_above - pad,
                    )
                };

            // Cross-axis (horizontal) clamping.
            // Use `translate` for overflow shifting — CSS `translate: X` uses 100% = element's
            // own width, unlike `left`/`right` where % = containing block width.
            let max_right = cb_width - pad;
            let align_style = match opts.align {
                FloatingAlign::Start => {
                    let l = t_left.max(pad);
                    // Shift left if right edge would exceed max_right
                    format!(
                        "left:{l}px;\
                         translate:min(0px,calc({max_right}px - {l}px - 100%)) 0;\
                         max-width:{max_w}px;"
                    )
                }
                FloatingAlign::End => {
                    let right = (cb_width - t_right).max(pad);
                    // Shift right if left edge would go below pad
                    format!(
                        "right:{right}px;\
                         translate:max(0px,calc({pad}px - {cb_width}px + {right}px + 100%)) 0;\
                         max-width:{max_w}px;"
                    )
                }
                FloatingAlign::Center => {
                    let center = t_left + t_width / 2.0;
                    // Center on trigger, then clamp both edges within [pad, max_right]
                    // translateX(-50%) centers; the min/max clamp prevents overflow.
                    format!(
                        "left:{center}px;\
                         translate:clamp(calc({pad}px - {center}px),-50%,calc({max_right}px - {center}px - 100%)) 0;\
                         max-width:{max_w}px;"
                    )
                }
            };

            let max_h = max_h.max(0.0);
            FloatingResult {
                style: format!(
                    "position:fixed;{top_style}{align_style}{width_style}max-height:{max_h}px;z-index:50;"
                ),
                actual_side,
            }
        }
        FloatingSide::Right | FloatingSide::Left => {
            let (actual_side, h_style, max_w_side) =
                if opts.side == FloatingSide::Right && space_right >= opts.flip_threshold {
                    let l = t_right + gap;
                    (
                        FloatingSide::Right,
                        format!("left:{l}px;"),
                        space_right - pad,
                    )
                } else if opts.side == FloatingSide::Left && space_left >= opts.flip_threshold {
                    let r = cb_width - t_left + gap;
                    (
                        FloatingSide::Left,
                        format!("right:{r}px;"),
                        space_left - pad,
                    )
                } else if space_right >= space_left {
                    let l = t_right + gap;
                    (
                        FloatingSide::Right,
                        format!("left:{l}px;"),
                        space_right - pad,
                    )
                } else {
                    let r = cb_width - t_left + gap;
                    (
                        FloatingSide::Left,
                        format!("right:{r}px;"),
                        space_left - pad,
                    )
                };

            // Cross-axis (vertical) clamping using translate
            let max_bottom = cb_height - pad;
            let max_h_side = cb_height - 2.0 * pad;
            let align_style = match opts.align {
                FloatingAlign::Start => {
                    let t = t_top.max(pad);
                    format!(
                        "top:{t}px;\
                         translate:0 min(0px,calc({max_bottom}px - {t}px - 100%));\
                         max-height:{max_h_side}px;"
                    )
                }
                FloatingAlign::End => {
                    let bottom = (cb_height - t_bottom).max(pad);
                    format!(
                        "bottom:{bottom}px;\
                         translate:0 max(0px,calc({pad}px - {cb_height}px + {bottom}px + 100%));\
                         max-height:{max_h_side}px;"
                    )
                }
                FloatingAlign::Center => {
                    let center = t_top + t_height / 2.0;
                    format!(
                        "top:{center}px;\
                         translate:0 clamp(calc({pad}px - {center}px),-50%,calc({max_bottom}px - {center}px - 100%));\
                         max-height:{max_h_side}px;"
                    )
                }
            };

            let max_w_side = max_w_side.max(0.0);
            FloatingResult {
                style: format!(
                    "position:fixed;{h_style}{align_style}max-width:{max_w_side}px;{width_style}z-index:50;"
                ),
                actual_side,
            }
        }
    }
}

/// Walk up ancestors to find a containing block created by `transform`,
/// `translate`, `rotate`, `scale`, `perspective`, `filter`, or
/// `backdrop-filter`. Returns `(top, left, width, height)` of the
/// containing block's bounding rect, or `None` if the viewport is
/// the containing block (the common case).
pub fn find_containing_block(el: &web_sys::HtmlElement) -> Option<(f64, f64, f64, f64)> {
    let window = web_sys::window()?;
    let mut ancestor = el.parent_element();
    while let Some(ref anc) = ancestor {
        if let Ok(Some(cs)) = window.get_computed_style(anc) {
            // Any of these properties create a new containing block for fixed elements.
            // In CSS, even `translate: 0 0` (not `none`) creates a containing block.
            let creates_cb = |prop: &str| -> bool {
                cs.get_property_value(prop)
                    .map(|v| !v.is_empty() && v != "none")
                    .unwrap_or(false)
            };
            if creates_cb("transform")
                || creates_cb("translate")
                || creates_cb("rotate")
                || creates_cb("scale")
                || creates_cb("perspective")
                || creates_cb("filter")
                || creates_cb("backdrop-filter")
            {
                let r = anc.get_bounding_client_rect();
                return Some((r.top(), r.left(), r.width(), r.height()));
            }
        }
        ancestor = anc.parent_element();
    }
    None
}

/// Re-position signal for open floating content.
///
/// While `open` is true the returned tick increments (coalesced to one per
/// animation frame) on any scroll (including nested scroll containers, via
/// capture), window resize, and size changes of the anchor or content. Read it
/// in the style closure that calls [`compute_floating_position`] so the popup
/// follows its anchor. Listeners and observers are removed when it closes or the
/// owner is disposed.
pub fn use_floating_updates<A, C>(open: Signal<bool>, anchor: A, content: C) -> Signal<u32>
where
    A: Fn() -> Option<web_sys::Element> + 'static,
    C: Fn() -> Option<web_sys::Element> + 'static,
{
    use leptos::__reexports::send_wrapper::SendWrapper;
    use leptos::wasm_bindgen::JsCast;
    use leptos::wasm_bindgen::closure::Closure;
    use std::cell::Cell;
    use std::rc::Rc;

    let tick = RwSignal::new(0u32);

    Effect::new(move |_| {
        if !open.get() {
            return;
        }
        let pending = Rc::new(Cell::new(false));
        let schedule = {
            let pending = pending.clone();
            move || {
                if pending.replace(true) {
                    return;
                }
                let pending = pending.clone();
                request_animation_frame(move || {
                    pending.set(false);
                    let _ = tick.try_update(|n| *n = n.wrapping_add(1));
                });
            }
        };

        let Some(window) = web_sys::window() else {
            return;
        };
        let target: web_sys::EventTarget = window.into();
        let s = schedule.clone();
        super::use_event_listener(target.clone(), "scroll", true, move |_| s());
        let s = schedule.clone();
        super::use_event_listener(target, "resize", false, move |_| s());

        let s = schedule.clone();
        let cb = Closure::<dyn Fn()>::new(move || s());
        if let Ok(observer) = web_sys::ResizeObserver::new(cb.as_ref().unchecked_ref()) {
            let held = SendWrapper::new((observer.clone(), cb));
            for el in [anchor(), content()].into_iter().flatten() {
                observer.observe(&el);
            }
            on_cleanup(move || {
                let (observer, _cb) = held.take();
                observer.disconnect();
            });
        }
        // Content created by `<Show>` mounts after this effect; re-measure.
        schedule();
    });

    tick.into()
}
