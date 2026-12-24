//! Reusable motion primitives for Home and Home Agentic views.
//!
//! Built directly on `gpui_kit::base::motion` (`Presence`, `MotionReveal`,
//! `Transition`, `spring`) and `cx.theme().motion_tokens()` so all animations
//! stay interruptible, theme-consistent, and honor `reduce_motion`.

use std::time::Duration;

use gpui_kit::base::motion::{MotionReveal, Presence, Transition, spring};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::gpui::{
    Animation, AnimationExt as _, AnyElement, App, ElementId, IntoElement, ParentElement as _,
    Styled as _, Window, div, ease_out_quint, pulsating_between, px,
};

/// Samples a `Presence` transition and returns its normalized progress (`0.0..=1.0`)
/// while the element should remain mounted, or `None` once `Absent`.
pub(crate) fn presence_progress(
    id: impl Into<ElementId>,
    present: bool,
    window: &mut Window,
    cx: &mut App,
) -> Option<f32> {
    let id = id.into();
    let motion = cx.theme().motion_tokens().clone();
    let sample = Presence::new(id, present)
        .transition(Transition::new(motion.duration_fast).easing(motion.easing_move))
        .sample(window, cx);
    sample
        .should_render()
        .then(|| sample.progress.clamp(0.0, 1.0))
}

/// Smoothly reveals or collapses vertical content using `Presence` + `MotionReveal`.
///
/// Returns `None` once the exit transition finishes (`PresencePhase::Absent`),
/// avoiding layout work for collapsed panels.
pub(crate) fn reveal_presence<F>(
    id: impl Into<ElementId>,
    present: bool,
    build_child: F,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement>
where
    F: FnOnce(&mut App) -> AnyElement,
{
    let id = id.into();
    let motion = cx.theme().motion_tokens().clone();
    let sample = Presence::new(id.clone(), present)
        .transition(Transition::new(motion.duration_fast).easing(motion.easing_move))
        .sample(window, cx);

    if !sample.should_render() {
        return None;
    }

    let progress = sample.progress.clamp(0.0, 1.0);
    let content = div().w_full().opacity(progress).child(build_child(cx));
    Some(MotionReveal::new(id, progress, content.into_any_element()).into_any_element())
}

/// Applies a crisp entrance transition when switching between Home sections.
pub(crate) fn section_fade_in(id: impl Into<ElementId>, child: impl IntoElement) -> AnyElement {
    let id = id.into();
    div()
        .size_full()
        .child(child)
        .with_animation(
            id,
            Animation::new(Duration::from_millis(180)).with_easing(ease_out_quint()),
            |el, delta| {
                el.opacity(0.84 + 0.16 * delta)
                    .pt(px((1.0 - delta) * 4.0))
            },
        )
        .into_any_element()
}

/// Applies a subtle continuous breathing opacity pulse (for hero emblem / live indicators).
pub(crate) fn breathing_pulse(
    id: impl Into<ElementId>,
    min_alpha: f32,
    max_alpha: f32,
    duration_ms: u64,
    child: impl IntoElement,
) -> AnyElement {
    div()
        .child(child)
        .with_animation(
            id.into(),
            Animation::new(Duration::from_millis(duration_ms))
                .repeat()
                .with_easing(pulsating_between(min_alpha, max_alpha)),
            gpui_kit::gpui::Styled::opacity,
        )
        .into_any_element()
}

/// Smoothly fades in freshly loaded content (e.g., rasterized PDF page replacing a Skeleton).
pub(crate) fn fade_in_once(
    id: impl Into<ElementId>,
    duration_ms: u64,
    child: impl IntoElement,
) -> AnyElement {
    div()
        .size_full()
        .child(child)
        .with_animation(
            id.into(),
            Animation::new(Duration::from_millis(duration_ms)).with_easing(ease_out_quint()),
            gpui_kit::gpui::Styled::opacity,
        )
        .into_any_element()
}

/// Interruptible spring value driven by `cx.theme().motion_tokens().spring_control`.
#[allow(dead_code)]
pub(crate) fn spring_factor(
    id: impl Into<ElementId>,
    target: f32,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    let policy = cx.theme().motion_tokens().spring_control;
    spring(id.into(), target, policy, window, cx)
}
