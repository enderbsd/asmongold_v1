//! Locomotion math: jump/gravity, evade dash cooldowns, and where aliens arrive on the open land.

use crate::{DASH_COOLDOWN, DASH_DURATION, DASH_SPEED};
use bevy_math::Vec2;

/// How far from the player a replacement alien arrives.
pub const ARRIVAL_RADIUS: f32 = 34.;

/// The opening crowd: a golden-angle spiral around the player's start.
#[must_use]
pub fn spawn_positions(count: u16) -> Vec<Vec2> {
    (0..count)
        .map(|index| {
            let i = f32::from(index);
            let angle = i * 2.399_963_1;
            let radius = (74. + 36. * i).sqrt();
            Vec2::new(angle.sin(), -angle.cos()) * radius
        })
        .collect()
}

/// Apply one fixed step of gravity, including a jump only on ground contact.
#[must_use]
pub fn vertical_speed(speed: f32, grounded: bool, jump: bool, dt: f32) -> f32 {
    if grounded && jump {
        7.0
    } else if grounded && speed <= 0. {
        -1.
    } else {
        (speed - 20. * dt).max(-32.)
    }
}

#[derive(Default, Clone, Debug)]
pub struct DashState {
    timer: f32,
    cooldown: f32,
    dir: Vec2,
}

impl DashState {
    pub fn trigger(&mut self, dir: Vec2) -> bool {
        if self.cooldown > 0. || self.timer > 0. {
            return false;
        }
        let Some(unit) = dir.try_normalize() else {
            return false;
        };
        self.dir = unit;
        self.timer = DASH_DURATION;
        self.cooldown = DASH_COOLDOWN;
        true
    }

    pub fn step(&mut self, dt: f32) -> Vec2 {
        self.cooldown = (self.cooldown - dt).max(0.);
        if self.timer <= 0. {
            return Vec2::ZERO;
        }
        let frac = (self.timer / DASH_DURATION).clamp(0., 1.);
        self.timer = (self.timer - dt).max(0.);
        self.dir * (DASH_SPEED * (0.45 + 0.55 * frac))
    }

    #[must_use]
    pub fn active(&self) -> bool {
        self.timer > 0.
    }
}

/// Search a ring of `ARRIVAL_RADIUS` around the player. Prefer a spot behind the camera,
/// then maximise clearance. Returns None if the entire ring is occupied.
#[must_use]
pub fn replacement(player: Vec2, forward: Vec2, occupied: &[Vec2]) -> Option<Vec2> {
    let mut best = None;
    let mut score = f32::NEG_INFINITY;
    for i in 0..96_u16 {
        let dir = Vec2::from_angle(f32::from(i) * std::f32::consts::TAU / 96.);
        let spot = player + dir * ARRIVAL_RADIUS;
        let clearance = occupied
            .iter()
            .map(|p| spot.distance(*p))
            .fold(12., f32::min);
        if clearance < 2.4 {
            continue;
        }
        let rank = clearance - 16. * dir.dot(forward);
        if rank > score {
            score = rank;
            best = Some(spot);
        }
    }
    best
}
