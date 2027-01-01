//! Cross-domain gameplay events decoupling simulation from presentation and reactions.

use crate::audio::PlaySfx;
use bevy::prelude::*;
use combat::FinisherKind;

#[derive(Message, Clone, Copy, Debug)]
pub enum FlightEvent {
    ChargeStarted { at: Vec3 },
    ChargePulse { at: Vec3, progress: f32 },
    TakeoffBoom { at: Vec3, radius: f32 },
    Landed { at: Vec3, impact: f32, heavy: bool },
}

#[derive(Message, Clone, Copy, Debug)]
pub struct DashEvent {
    pub at: Vec3,
    pub dir: Vec2,
}

#[derive(Message, Clone, Copy, Debug)]
pub struct BlitzHitEvent {
    pub at: Vec3,
    pub dir: Vec3,
}

#[derive(Message, Clone, Copy, Debug)]
pub enum RipEvent {
    Grabbed,
    Struggled,
    Snapped {
        socket: Vec3,
        forward: Vec3,
        ripped: u32,
    },
    Impact {
        kind: FinisherKind,
        at: Vec3,
        linear: Vec3,
        kick: f32,
        particles: u8,
    },
    ArmReleased,
}

pub struct EventsPlugin;

impl Plugin for EventsPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<PlaySfx>()
            .add_message::<FlightEvent>()
            .add_message::<DashEvent>()
            .add_message::<BlitzHitEvent>()
            .add_message::<RipEvent>();
    }
}
