//! Pure deterministic GoW-paced combat math: theatrical combos, rip phases, PD tracking, shockwaves.
pub use bevy_math::{EulerRot, Quat, Vec2, Vec3};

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

const K_POS: f32 = 28.;
const MAX_LIN_SPEED: f32 = 38.;
const K_ROT: f32 = 22.;
const MAX_ANG_SPEED: f32 = 28.;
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

/// Subtle God of War time-dilation ramp during peak rip tension (`0.65x` right before snap).
#[must_use]
pub fn rip_time_scale(progress: f32) -> f32 {
    let (phase, u) = rip_phase(progress);
    match phase {
        RipPhase::Clamp => 1.0,
        RipPhase::Tug => 1.0 - 0.35 * smoothstep(0.15, 0.95, u),
        RipPhase::Snap => 0.65 + 0.35 * smoothstep(0., 0.6, u),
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

/// Decaying GoW-style hit counter and combat rank.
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

/// Compute heavy physics knockback impulse and combat feedback from a forearm or thrown-arm impact.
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
    let intensity = ((speed - HIT_MIN_SPEED) / 15.).clamp(0.30, 1.8);
    let mult = if is_thrown { 1.28 } else { 1.0 };
    let horiz = (12.5 + 15.0 * intensity) * mult;
    let lift = (5.8 + 4.8 * intensity) * mult;
    let impulse = (dir * horiz + Vec3::Y * lift) * MONSTER_MASS;
    let spin_axis = Vec3::Y.cross(dir).try_normalize().unwrap_or(Vec3::X);
    let torque = (spin_axis * (7.5 + 6.0 * intensity) + Vec3::Y * (3.0 * intensity)) * MONSTER_MASS;
    let hitstop = (0.050 + 0.028 * intensity.min(1.2)).clamp(0.050, 0.084);
    let shake = (0.12 + 0.16 * intensity.min(1.3)).clamp(0.12, 0.34);
    Some(ImpactImpulse {
        impulse,
        torque,
        hitstop,
        shake,
        strength: intensity.clamp(0.30, 1.6),
    })
}

/// Distance-attenuated radial shockwave launch impulse for Overhead Slams and Rip Snaps.
#[must_use]
pub fn radial_blast_impulse(
    origin: Vec3,
    target: Vec3,
    radius: f32,
    force: f32,
    lift: f32,
) -> Option<(Vec3, Vec3)> {
    let offset = (target - origin).with_y(0.);
    let dist = offset.length();
    if dist > radius {
        return None;
    }
    let dir = offset.try_normalize().unwrap_or(Vec3::NEG_Z);
    let falloff = 1. - 0.55 * (dist / radius.max(0.01));
    let impulse = (dir * (force * falloff) + Vec3::Y * (lift * falloff)) * MONSTER_MASS;
    let spin_axis = Vec3::Y.cross(dir).try_normalize().unwrap_or(Vec3::X);
    let torque = (spin_axis * (8.5 * falloff) + Vec3::Y * (3.2 * falloff)) * MONSTER_MASS;
    Some((impulse, torque))
}

/// Spaced alien arena ring layout for towering brutes.
#[must_use]
pub fn spawn_positions(count: u16) -> Vec<Vec2> {
    let limit = Vec2::splat(EDGE - 5.0);
    (0..count)
        .map(|index| {
            let i = f32::from(index);
            let angle = i * 2.399_963_1;
            let radius = (74. + 36. * i).sqrt();
            (Vec2::new(angle.sin(), -angle.cos()) * radius).clamp(-limit, limit)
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
