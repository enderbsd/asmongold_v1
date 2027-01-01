//! Three-beat theatrical melee combo, swing pose curves, and decaying hit rank counter.

use crate::smoothstep;
use bevy_math::{EulerRot, Quat, Vec3};

const COMBO_RESET: f32 = 0.72;
const HIT_DECAY: f32 = 4.0;
const SLAM_TRIGGER_T: f32 = 0.60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwingKind {
    Forehand,
    Backhand,
    Overhead,
    Shove,
}

impl SwingKind {
    #[must_use]
    pub const fn duration(self) -> f32 {
        match self {
            Self::Forehand => 0.56,
            Self::Backhand => 0.52,
            Self::Overhead => 0.72,
            Self::Shove => 0.34,
        }
    }

    #[must_use]
    pub const fn active_window(self) -> (f32, f32) {
        match self {
            Self::Forehand => (0.26, 0.68),
            Self::Backhand => (0.22, 0.66),
            Self::Overhead => (0.34, 0.72),
            Self::Shove => (0.20, 0.58),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct SwingPose {
    pub grip_offset: Vec3,
    pub grip_rotation: Quat,
    pub torso_yaw: f32,
    pub torso_pitch: f32,
    pub lunge: f32,
    pub active: bool,
}

impl Default for SwingPose {
    fn default() -> Self {
        Self::guard()
    }
}

impl SwingPose {
    #[must_use]
    pub fn guard() -> Self {
        Self {
            grip_offset: Vec3::new(0.46, -0.14, -0.58),
            grip_rotation: Quat::from_euler(EulerRot::YXZ, -0.24, -0.56, -0.28),
            torso_yaw: 0.,
            torso_pitch: 0.,
            lunge: 0.,
            active: false,
        }
    }
}

fn blend_pose(a: SwingPose, b: SwingPose, t: f32, active: bool) -> SwingPose {
    SwingPose {
        grip_offset: a.grip_offset.lerp(b.grip_offset, t),
        grip_rotation: a.grip_rotation.slerp(b.grip_rotation, t),
        torso_yaw: a.torso_yaw + (b.torso_yaw - a.torso_yaw) * t,
        torso_pitch: a.torso_pitch + (b.torso_pitch - a.torso_pitch) * t,
        lunge: a.lunge + (b.lunge - a.lunge) * t,
        active,
    }
}

fn keyframes(kind: SwingKind) -> (SwingPose, SwingPose) {
    match kind {
        SwingKind::Forehand => (
            SwingPose {
                grip_offset: Vec3::new(1.06, 0.08, -0.26),
                grip_rotation: Quat::from_euler(EulerRot::YXZ, -1.65, -0.24, -1.38),
                torso_yaw: -0.78,
                torso_pitch: 0.12,
                lunge: 0.,
                active: false,
            },
            SwingPose {
                grip_offset: Vec3::new(-0.98, -0.10, -1.04),
                grip_rotation: Quat::from_euler(EulerRot::YXZ, 1.72, -0.42, 1.32),
                torso_yaw: 0.84,
                torso_pitch: -0.18,
                lunge: 1.,
                active: true,
            },
        ),
        SwingKind::Backhand => (
            SwingPose {
                grip_offset: Vec3::new(-0.98, 0.10, -0.32),
                grip_rotation: Quat::from_euler(EulerRot::YXZ, 1.66, -0.20, 1.38),
                torso_yaw: 0.78,
                torso_pitch: 0.10,
                lunge: 0.,
                active: false,
            },
            SwingPose {
                grip_offset: Vec3::new(1.06, -0.06, -1.00),
                grip_rotation: Quat::from_euler(EulerRot::YXZ, -1.70, -0.38, -1.32),
                torso_yaw: -0.82,
                torso_pitch: -0.16,
                lunge: 1.,
                active: true,
            },
        ),
        SwingKind::Overhead => (
            SwingPose {
                grip_offset: Vec3::new(0.12, 0.88, -0.16),
                grip_rotation: Quat::from_euler(EulerRot::YXZ, 0.0, 1.15, -0.10),
                torso_yaw: -0.18,
                torso_pitch: 0.34,
                lunge: 0.,
                active: false,
            },
            SwingPose {
                grip_offset: Vec3::new(0.06, -0.62, -1.10),
                grip_rotation: Quat::from_euler(EulerRot::YXZ, 0.08, -2.30, 0.12),
                torso_yaw: 0.24,
                torso_pitch: -0.44,
                lunge: 1.,
                active: true,
            },
        ),
        SwingKind::Shove => (
            SwingPose {
                grip_offset: Vec3::new(0.30, -0.06, -0.22),
                grip_rotation: Quat::IDENTITY,
                torso_yaw: -0.28,
                torso_pitch: 0.08,
                lunge: 0.,
                active: false,
            },
            SwingPose {
                grip_offset: Vec3::new(0.14, 0.04, -0.94),
                grip_rotation: Quat::IDENTITY,
                torso_yaw: 0.32,
                torso_pitch: -0.22,
                lunge: 1.,
                active: true,
            },
        ),
    }
}

/// Evaluate theatrical anticipation → explosive cleave → weighty follow-through for `t` in `[0, 1]`.
#[must_use]
pub fn swing_pose(kind: SwingKind, t: f32) -> SwingPose {
    let t = t.clamp(0., 1.);
    let guard = SwingPose::guard();
    let (coil, finish) = keyframes(kind);
    let (a0, a1) = kind.active_window();
    let active = t >= a0 && t <= a1;
    if t < a0 {
        let u = smoothstep(0., a0, t);
        blend_pose(guard, coil, u, false)
    } else if t < a1 {
        let u = smoothstep(a0, a1, t);
        let snap = u.powf(0.66);
        blend_pose(coil, finish, snap, active)
    } else {
        let u = smoothstep(a1, 1., t);
        blend_pose(finish, guard, u, false)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct SwingTick {
    pub started: Option<SwingKind>,
    pub slam_impact: bool,
    pub pose: SwingPose,
}

#[derive(Default, Clone, Debug)]
pub struct ComboState {
    pub active: Option<SwingKind>,
    pub elapsed: f32,
    next_beat: u8,
    combo_window: f32,
    buffered: bool,
    slam_fired: bool,
}

impl ComboState {
    #[must_use]
    pub fn progress(&self) -> f32 {
        self.active
            .map_or(0., |kind| (self.elapsed / kind.duration()).clamp(0., 1.))
    }

    pub fn cancel(&mut self) {
        self.active = None;
        self.elapsed = 0.;
        self.buffered = false;
        self.slam_fired = false;
    }

    fn next_arm_swing(&mut self) -> SwingKind {
        let kind = match self.next_beat % 3 {
            0 => SwingKind::Forehand,
            1 => SwingKind::Backhand,
            _ => SwingKind::Overhead,
        };
        self.next_beat = (self.next_beat + 1) % 3;
        kind
    }

    pub fn step(&mut self, dt: f32, has_arm: bool, pressed: bool, held: bool) -> SwingTick {
        let mut started = None;
        let mut slam_impact = false;
        if let Some(kind) = self.active {
            self.elapsed += dt;
            let duration = kind.duration();
            if pressed && self.elapsed >= duration * 0.42 {
                self.buffered = true;
            }
            if kind == SwingKind::Overhead
                && !self.slam_fired
                && self.elapsed >= duration * SLAM_TRIGGER_T
            {
                self.slam_fired = true;
                slam_impact = true;
            }
            if self.elapsed >= duration {
                self.active = None;
                self.elapsed = 0.;
                self.slam_fired = false;
                self.combo_window = COMBO_RESET;
                if has_arm && (self.buffered || held) {
                    self.buffered = false;
                    let next = self.next_arm_swing();
                    self.active = Some(next);
                    started = Some(next);
                } else {
                    self.buffered = false;
                }
            }
        } else {
            self.combo_window = (self.combo_window - dt).max(0.);
            if self.combo_window <= 0. {
                self.next_beat = 0;
            }
            if pressed || (held && has_arm) {
                let next = if has_arm {
                    self.next_arm_swing()
                } else {
                    SwingKind::Shove
                };
                self.active = Some(next);
                self.elapsed = 0.;
                self.buffered = false;
                self.slam_fired = false;
                started = Some(next);
            }
        }
        let pose = self
            .active
            .map_or_else(SwingPose::guard, |kind| swing_pose(kind, self.progress()));
        SwingTick {
            started,
            slam_impact,
            pose,
        }
    }
}

/// Decaying hit counter and combat rank callout.
#[derive(Default, Clone, Debug)]
pub struct HitCounter {
    pub hits: u16,
    pub decay: f32,
}

impl HitCounter {
    pub fn register(&mut self, count: u16) -> u16 {
        if count > 0 {
            self.hits = self.hits.saturating_add(count);
            self.decay = HIT_DECAY;
        }
        self.hits
    }

    pub fn step(&mut self, dt: f32) {
        if self.decay > 0. {
            self.decay = (self.decay - dt).max(0.);
            if self.decay <= 0. {
                self.hits = 0;
            }
        }
    }

    #[must_use]
    pub const fn rank(&self) -> &'static str {
        if self.hits >= 20 {
            "GODLIKE!"
        } else if self.hits >= 12 {
            "CARNAGE!"
        } else if self.hits >= 6 {
            "BRUTAL!"
        } else if self.hits >= 3 {
            "SAVAGE!"
        } else {
            ""
        }
    }
}
