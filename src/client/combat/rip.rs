//! Theatrical three-phase chest-arm rip timing and slow-motion ramp.

use crate::smoothstep;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RipPhase {
    Clamp,
    Tug,
    Snap,
}

/// Split normalized rip progress `[0, 1]` into theatrical phase and local phase progress.
#[must_use]
pub fn rip_phase(progress: f32) -> (RipPhase, f32) {
    let p = progress.clamp(0., 1.);
    if p < 0.25 {
        (RipPhase::Clamp, p / 0.25)
    } else if p < 0.82 {
        (RipPhase::Tug, (p - 0.25) / 0.57)
    } else {
        (RipPhase::Snap, (p - 0.82) / 0.18)
    }
}

/// Subtle time-dilation ramp during peak rip tension (`0.65x` right before snap).
#[must_use]
pub fn rip_time_scale(progress: f32) -> f32 {
    let (phase, u) = rip_phase(progress);
    match phase {
        RipPhase::Clamp => 1.0,
        RipPhase::Tug => 1.0 - 0.35 * smoothstep(0.15, 0.95, u),
        RipPhase::Snap => 0.65 + 0.35 * smoothstep(0., 0.6, u),
    }
}
