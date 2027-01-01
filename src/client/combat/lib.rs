//! Pure deterministic combat math: combos, rip phases, PD arm tracking, impulses, and movement.

#![forbid(unsafe_code)]

pub mod combo;
pub mod impulse;
pub mod movement;
pub mod rip;

pub use bevy_math::{EulerRot, Quat, Vec2, Vec3};
pub use combo::{ComboState, HitCounter, SwingKind, SwingPose, SwingTick, swing_pose};
pub use impulse::{ImpactImpulse, impact_impulse, pd_track_velocity, radial_blast_impulse};
pub use movement::{DashState, spawn_positions, vertical_speed};
pub use rip::{RipPhase, rip_phase, rip_time_scale};

pub const MONSTER_COUNT: u16 = 18;
pub const MONSTER_MASS: f32 = 74.;
pub const EDGE: f32 = 40.;
pub const HZ: f32 = 60.;
pub const STEP: f32 = 1. / HZ;
pub const RIP_REACH: f32 = 4.0;
pub const RIP_DURATION: f32 = 0.64;
pub const SLAM_RADIUS: f32 = 5.6;
pub const RIP_BLAST_RADIUS: f32 = 5.2;
pub const HIT_MIN_SPEED: f32 = 4.6;
pub const DOMINO_MIN_SPEED: f32 = 4.2;
pub const DASH_COOLDOWN: f32 = 0.50;
pub const DASH_DURATION: f32 = 0.16;
pub const DASH_SPEED: f32 = 19.5;
pub const DASH_INVULN: f32 = 0.24;

pub(crate) fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
