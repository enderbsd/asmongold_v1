//! Pure deterministic combat math: swing combos, PD arm tracking, impact impulses, and movement.
pub use bevy_math::{EulerRot, Quat, Vec2, Vec3};

pub const MONSTER_COUNT: u16 = 24;
pub const MONSTER_MASS: f32 = 62.;
pub const EDGE: f32 = 40.;
pub const HZ: f32 = 60.;
pub const STEP: f32 = 1. / HZ;
pub const RIP_REACH: f32 = 3.6;
pub const RIP_DURATION: f32 = 0.26;
pub const HIT_MIN_SPEED: f32 = 5.0;
pub const DOMINO_MIN_SPEED: f32 = 4.6;
pub const DASH_COOLDOWN: f32 = 0.55;
pub const DASH_DURATION: f32 = 0.14;
pub const DASH_SPEED: f32 = 18.5;

const K_POS: f32 = 30.;
const MAX_LIN_SPEED: f32 = 36.;
const K_ROT: f32 = 24.;
const MAX_ANG_SPEED: f32 = 28.;
const COMBO_RESET: f32 = 0.50;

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
            Self::Forehand => 0.34,
            Self::Backhand => 0.32,
            Self::Overhead => 0.42,
            Self::Shove => 0.24,
        }
    }

    #[must_use]
    pub const fn active_window(self) -> (f32, f32) {
        match self {
            Self::Forehand | Self::Backhand => (0.20, 0.72),
            Self::Overhead => (0.26, 0.76),
            Self::Shove => (0.18, 0.58),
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
            grip_offset: Vec3::new(0.42, -0.14, -0.58),
            grip_rotation: Quat::from_euler(EulerRot::YXZ, -0.22, -0.58, -0.26),
            torso_yaw: 0.,
            torso_pitch: 0.,
            lunge: 0.,
            active: false,
        }
    }
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0., 1.);
    t * t * (3. - 2. * t)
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
                grip_offset: Vec3::new(0.84, 0.04, -0.32),
                grip_rotation: Quat::from_euler(EulerRot::YXZ, -1.35, -0.28, -1.25),
                torso_yaw: -0.52,
                torso_pitch: 0.08,
                lunge: 0.,
                active: false,
            },
            SwingPose {
                grip_offset: Vec3::new(-0.74, -0.06, -0.92),
                grip_rotation: Quat::from_euler(EulerRot::YXZ, 1.48, -0.42, 1.22),
                torso_yaw: 0.62,
                torso_pitch: -0.14,
                lunge: 1.,
                active: true,
            },
        ),
        SwingKind::Backhand => (
            SwingPose {
                grip_offset: Vec3::new(-0.76, 0.06, -0.38),
                grip_rotation: Quat::from_euler(EulerRot::YXZ, 1.38, -0.24, 1.28),
                torso_yaw: 0.56,
                torso_pitch: 0.06,
                lunge: 0.,
                active: false,
            },
            SwingPose {
                grip_offset: Vec3::new(0.84, -0.04, -0.88),
                grip_rotation: Quat::from_euler(EulerRot::YXZ, -1.46, -0.36, -1.24),
                torso_yaw: -0.58,
                torso_pitch: -0.12,
                lunge: 1.,
                active: true,
            },
        ),
        SwingKind::Overhead => (
            SwingPose {
                grip_offset: Vec3::new(0.14, 0.68, -0.24),
                grip_rotation: Quat::from_euler(EulerRot::YXZ, 0.0, 0.92, -0.12),
                torso_yaw: -0.16,
                torso_pitch: 0.24,
                lunge: 0.,
                active: false,
            },
            SwingPose {
                grip_offset: Vec3::new(0.06, -0.46, -0.98),
                grip_rotation: Quat::from_euler(EulerRot::YXZ, 0.08, -2.08, 0.14),
                torso_yaw: 0.22,
                torso_pitch: -0.34,
                lunge: 1.,
                active: true,
            },
        ),
        SwingKind::Shove => (
            SwingPose {
                grip_offset: Vec3::new(0.28, -0.06, -0.24),
                grip_rotation: Quat::IDENTITY,
                torso_yaw: -0.22,
                torso_pitch: 0.05,
                lunge: 0.,
                active: false,
            },
            SwingPose {
                grip_offset: Vec3::new(0.14, 0.04, -0.88),
                grip_rotation: Quat::IDENTITY,
                torso_yaw: 0.24,
                torso_pitch: -0.18,
                lunge: 1.,
                active: true,
            },
        ),
    }
}

/// Evaluate a non-linear anticipation → strike → follow-through pose for normalized `t` in `[0, 1]`.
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
        let snap = u.powf(0.72);
        blend_pose(coil, finish, snap, active)
    } else {
        let u = smoothstep(a1, 1., t);
        blend_pose(finish, guard, u, false)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct SwingTick {
    pub started: Option<SwingKind>,
    pub pose: SwingPose,
}

#[derive(Default, Clone, Debug)]
pub struct ComboState {
    pub active: Option<SwingKind>,
    pub elapsed: f32,
    next_beat: u8,
    combo_window: f32,
    buffered: bool,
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
        if let Some(kind) = self.active {
            self.elapsed += dt;
            let duration = kind.duration();
            if pressed && self.elapsed >= duration * 0.45 {
                self.buffered = true;
            }
            if self.elapsed >= duration {
                self.active = None;
                self.elapsed = 0.;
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
                started = Some(next);
            }
        }
        let pose = self
            .active
            .map_or_else(SwingPose::guard, |kind| swing_pose(kind, self.progress()));
        SwingTick { started, pose }
    }
}

/// Clamped proportional-derivative velocity solver driving a dynamic rigid body toward a target pose.
#[must_use]
pub fn pd_track_velocity(
    current_pos: Vec3,
    current_rot: Quat,
    target_pos: Vec3,
    target_rot: Quat,
    target_vel: Vec3,
) -> (Vec3, Vec3) {
    let lin_err = target_pos - current_pos;
    let linvel = (lin_err * K_POS + target_vel).clamp_length_max(MAX_LIN_SPEED);

    let mut dq = target_rot.normalize() * current_rot.normalize().conjugate();
    if dq.w < 0. {
        dq = -dq;
    }
    let (axis, angle) = dq.to_axis_angle();
    let angvel = if angle > 1e-4 && axis.is_finite() {
        (axis * (angle * K_ROT)).clamp_length_max(MAX_ANG_SPEED)
    } else {
        Vec3::ZERO
    };
    (linvel, angvel)
}

#[derive(Clone, Copy, Debug)]
pub struct ImpactImpulse {
    pub impulse: Vec3,
    pub torque: Vec3,
    pub hitstop: f32,
    pub shake: f32,
    pub strength: f32,
}

/// Compute physics knockback impulse and combat feedback from a forearm or thrown-arm impact.
#[must_use]
pub fn impact_impulse(tip_vel: Vec3, fallback_dir: Vec3, is_thrown: bool) -> Option<ImpactImpulse> {
    let speed = tip_vel.length();
    if speed < HIT_MIN_SPEED {
        return None;
    }
    let dir = tip_vel
        .with_y(0.)
        .try_normalize()
        .or_else(|| fallback_dir.with_y(0.).try_normalize())
        .unwrap_or(Vec3::NEG_Z);
    let intensity = ((speed - HIT_MIN_SPEED) / 16.).clamp(0.25, 1.8);
    let mult = if is_thrown { 1.25 } else { 1.0 };
    let horiz = (11.5 + 14.0 * intensity) * mult;
    let lift = (4.8 + 4.4 * intensity) * mult;
    let impulse = (dir * horiz + Vec3::Y * lift) * MONSTER_MASS;
    let spin_axis = Vec3::Y.cross(dir).try_normalize().unwrap_or(Vec3::X);
    let torque = (spin_axis * (6.5 + 5.5 * intensity) + Vec3::Y * (2.4 * intensity)) * MONSTER_MASS;
    let hitstop = (0.036 + 0.022 * intensity.min(1.)).clamp(0.036, 0.062);
    let shake = (0.09 + 0.14 * intensity.min(1.2)).clamp(0.09, 0.28);
    Some(ImpactImpulse {
        impulse,
        torque,
        hitstop,
        shake,
        strength: intensity.clamp(0.25, 1.5),
    })
}

/// Sunflower ring layout for large monsters with safe spacing around the center spawn.
#[must_use]
pub fn spawn_positions(count: u16) -> Vec<Vec2> {
    let limit = Vec2::splat(EDGE - 4.5);
    (0..count)
        .map(|index| {
            let i = f32::from(index);
            let angle = i * 2.399_963_1;
            let radius = (64. + 26. * i).sqrt();
            (Vec2::new(angle.sin(), -angle.cos()) * radius).clamp(-limit, limit)
        })
        .collect()
}

/// Apply one fixed step of gravity, including a jump only on ground contact.
#[must_use]
pub fn vertical_speed(speed: f32, grounded: bool, jump: bool, dt: f32) -> f32 {
    if grounded && jump {
        6.8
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
