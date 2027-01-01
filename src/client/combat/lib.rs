//! Deterministic movement, crowd placement and cinematic timing.

#![forbid(unsafe_code)]

pub mod finisher;
pub mod flight;
pub mod knockback;
pub mod movement;
pub mod rip;

pub use bevy_math::{Vec2, Vec3};
pub use finisher::{FinisherDeck, FinisherKind, FinisherSpec};
pub use flight::{
    FLIGHT_ALTITUDE_MAX, FLIGHT_BLAST_RADIUS, FLIGHT_BOOST_SPEED, FLIGHT_CHARGE_TIME,
    FLIGHT_CRUISE_SPEED, FlightConfig, FlightInput, FlightPhase, FlightState, FlightTick,
    JUMP_SPEED, LANDING_DURATION, SpaceState, TAKEOFF_DURATION, TAKEOFF_SPEED, TAP_JUMP_WINDOW,
};
pub use knockback::{blitz_knockback, radial_knockback};
pub use movement::{DashState, spawn_positions, vertical_speed};
pub use rip::{RipPhase, RipSequence};

pub const MONSTER_COUNT: u16 = 18;
pub const MONSTER_MASS: f32 = 74.;
pub const EDGE: f32 = 40.;
pub const HZ: u16 = 60;
pub const STEP: f32 = 1. / HZ as f32;
pub const RIP_REACH: f32 = 4.0;
pub const DASH_COOLDOWN: f32 = 0.50;
pub const DASH_DURATION: f32 = 0.16;
pub const DASH_SPEED: f32 = 19.5 * 1.15;

pub(crate) fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
