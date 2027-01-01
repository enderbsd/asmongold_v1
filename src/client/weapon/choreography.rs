//! Pose keys in attack space. +X is the striking side, +Z points at the victim.
use super::Action;
use crate::enemy::CHEST_SOCKET_LOCAL;
use bevy::prelude::*;
use combat::FinisherKind::{
    Backhand, Clothesline, DoublePalm, Executioner, Hammer, Haymaker, Headbutt, Knee, Spartan,
    Uppercut,
};

impl Action {
    pub fn vector(self, v: Vec3) -> Vec3 {
        self.forward.cross(Vec3::Y) * (self.side * v.x) + Vec3::Y * v.y + self.forward * v.z
    }

    pub fn point(self, p: Vec3) -> Vec3 {
        self.stand - Vec3::Y * 0.30 + self.vector(p)
    }

    /// Displacement, yaw and pitch of the alien before the physics handoff.
    pub fn lean(self) -> Transform {
        let w = self.clock.windup();
        let t = self.clock.tension();
        let (pull, yaw, pitch) = match self.kind {
            Headbutt => (-0.06, 0., -0.46),
            Knee => (0.29, 0.08, -0.74),
            Hammer => (0.14, 0.03, -0.62),
            Uppercut => (0.13, 0., -0.24),
            Spartan | DoublePalm => (-0.04, 0., 0.08),
            Backhand | Haymaker => (0.04, 0.38, -0.12),
            Clothesline | Executioner => (0.18, -0.27, -0.22),
        };
        let bow = match self.kind {
            Headbutt => 0.33,
            Knee => 0.08,
            _ => 0.,
        };
        Transform::from_xyz(0., -0.07 * t - bow * w, -0.11 * t - pull * w).with_rotation(
            Quat::from_euler(
                EulerRot::YXZ,
                yaw * self.side * w,
                -0.28 * t + (pitch + 0.28) * w,
                0.,
            ),
        )
    }

    pub fn attached(self) -> Transform {
        let t = self.clock.tension();
        Transform::from_translation(CHEST_SOCKET_LOCAL)
            .with_rotation(Quat::from_euler(
                EulerRot::YXZ,
                -self.side * 0.48 * self.clock.grip(),
                -0.52 + 0.32 * t,
                0.,
            ))
            .with_scale(Vec3::new(1. - 0.16 * t, 1. - 0.16 * t, 1. + 0.53 * t))
    }

    pub(super) fn socket(self) -> Transform {
        // After separation the arm starts from the snap pose, independent of torso recoil.
        let snap = Self {
            clock: self.clock.through(combat::RipPhase::Snap),
            ..self
        };
        self.body * snap.lean() * snap.attached()
    }

    pub(super) fn arm_pose(self) -> Transform {
        let mut pose = self.socket();
        let w = self.clock.windup();
        let (root, direction) = match self.kind {
            Backhand => {
                let s = self.clock.strike();
                (
                    Vec3::new(0.83, 0.44, 0.6).lerp(Vec3::new(0.68, 0.78, 0.94), s),
                    Vec3::new(1., 0.24, 0.25).lerp(Vec3::new(-0.85, 0.05, 0.5), s),
                )
            }
            DoublePalm => (Vec3::new(0., -0.05, 0.85), Vec3::new(-0.6, -0.8, 0.)),
            Uppercut | Knee => (Vec3::new(-0.32, 0., 0.76), Vec3::new(-0.94, -0.38, 0.)),
            _ => (Vec3::new(-0.44, 0.28, 0.81), Vec3::new(-1., 0.1, -0.15)),
        };
        let rot = Quat::from_rotation_arc(Vec3::NEG_Z, self.vector(direction).normalize());
        pose.translation = pose.translation.lerp(self.point(root), w);
        pose.rotation = pose.rotation.slerp(rot, w);
        pose.scale = pose.scale.lerp(Vec3::ONE, w);
        pose
    }

    pub fn contact(self) -> Vec3 {
        let local = match self.kind {
            Uppercut => Vec3::new(0., 0.81, -0.53),
            Headbutt | Haymaker | Executioner | Hammer => Vec3::new(0., 1.06, -0.48),
            Clothesline | Backhand => Vec3::new(0., 0.72, -0.48),
            Spartan | DoublePalm | Knee => CHEST_SOCKET_LOCAL,
        };
        (self.body * self.lean()).transform_point(local)
    }

    pub fn focus(self) -> Vec3 {
        let grip = self.socket().transform_point(Vec3::new(0., 0.1, -0.22));
        let travel = self.vector(self.kind.spec().launch) * 0.022 * self.clock.follow();
        grip.lerp(self.contact() + travel, self.clock.windup())
    }

    /// World-space wrist positions, including the shared grip until separation.
    pub fn fist(self, side: f32) -> Vec3 {
        let lead = self.side * side > 0.;
        let sign = self.side * side;
        let grip = self
            .arm_pose()
            .transform_point(Vec3::new(0., -0.035, -0.42))
            + self.vector(Vec3::X * sign * 0.17);
        let guard = self.point(Vec3::new(0.39 * sign, 0.4, 0.53));
        let w = self.clock.windup();
        let s = self.clock.strike();
        let f = self.clock.follow();
        let hit = self.contact();
        let (chamber, end) = match self.kind {
            DoublePalm => (
                Vec3::new(sign * 0.28, 0.35, 0.36),
                hit + self.vector(Vec3::X * sign * 0.19),
            ),
            Headbutt | Knee => (
                Vec3::new(sign * 0.5, 0.78, 1.02),
                hit + self.vector(Vec3::new(sign * 0.43, 0.04, -0.08)),
            ),
            Hammer => (
                Vec3::new(sign * 0.13, 1.29, 0.38),
                hit + self.vector(Vec3::X * sign * 0.13),
            ),
            Backhand => return grip.lerp(guard, f),
            _ if !lead => (
                Vec3::new(-0.55, 0.24, 0.62),
                self.point(Vec3::new(-0.52, 0.21, 0.26)),
            ),
            Uppercut => (Vec3::new(0.36, -0.1, 0.34), hit + Vec3::Y * 0.29 * f),
            Haymaker => (
                Vec3::new(0.91, 0.59, 0.1),
                hit - self.vector(Vec3::X * 0.42 * f),
            ),
            Clothesline => (
                Vec3::new(0.88, 0.48, 0.16),
                hit - self.vector(Vec3::X * 0.46),
            ),
            Executioner => (
                Vec3::new(0.3, 0.73, -0.36),
                hit - self.vector(Vec3::new(0.48, 0.12, 0.27)),
            ),
            Spartan => (
                Vec3::new(0.47, 0.73, 0.62),
                self.point(Vec3::new(0.64, 0.27, 0.13)),
            ),
        };
        let pull = if lead || matches!(self.kind, DoublePalm | Hammer | Headbutt | Knee) {
            w
        } else {
            s
        };
        let path = grip.lerp(self.point(chamber), pull).lerp(end, s);
        path.lerp(guard, f * f * 0.77)
    }

    pub fn elbow(self, side: f32, rest: Vec3) -> Vec3 {
        if self.side * side < 0. {
            return rest;
        }
        let target = match self.kind {
            Executioner => self.contact(),
            Clothesline => self.contact() + self.vector(Vec3::new(0.2, 0., -0.04)),
            _ => return rest,
        };
        rest.lerp(target, self.clock.strike() * (1. - self.clock.follow()))
    }
}

impl Action {
    /// Move the shoulders under the strike, then unwind while the victim flies.
    pub fn torso(self) -> Transform {
        let w = self.clock.windup();
        let s = self.clock.strike();
        let f = self.clock.follow();
        let weight = self.clock.grip();
        let (coil, turn, lean, step) = match self.kind {
            Uppercut => (-0.52, 0.62, 0.14, 0.48),
            Spartan => (0.38, -0.54, 0.42, 0.08),
            Backhand => (-0.85, 0.96, -0.22, 0.18),
            Headbutt => (0.04, 0., -0.37, 0.46),
            Hammer => (-0.08, 0.12, -0.68, 0.3),
            Haymaker => (-0.98, 0.88, -0.34, 0.43),
            Knee => (-0.37, 0.21, 0.09, 0.28),
            Clothesline => (-0.72, 0.86, -0.34, 0.7),
            DoublePalm => (-0.16, 0., -0.46, 0.42),
            Executioner => (2.8, std::f32::consts::TAU - 0.62, -0.3, 0.51),
        };
        let yaw = 0.35 * self.clock.tension() * (1. - w) + coil * w + (turn - coil) * s;
        let pitch = -0.25 + 0.55 * self.clock.tension() + (lean - 0.3) * s;
        let settle = weight * (1. - 0.77 * f);
        let twist = if self.kind == Executioner {
            yaw + (std::f32::consts::TAU - turn) * f
        } else {
            yaw * settle
        };
        Transform::from_xyz(0., -0.12 * w * (1. - s), -step * s * settle).with_rotation(
            Quat::from_euler(EulerRot::YXZ, self.side * twist, pitch * settle, 0.),
        )
    }

    pub fn head(self) -> Transform {
        let strike = self.clock.strike() * (1. - self.clock.follow());
        let pitch = if self.kind == Headbutt {
            -0.45 * strike
        } else {
            0.1 * self.clock.tension() * self.clock.grip()
        };
        let neck = Vec3::Y * 0.51;
        let rotation = Quat::from_rotation_x(pitch);
        Transform::from_translation(neck - rotation * neck).with_rotation(rotation)
    }

    /// World-space knee and ankle targets for the two rising leg strikes.
    pub fn kick(self, side: f32) -> Option<(Vec3, Vec3, f32)> {
        if side * self.side < 0. || !matches!(self.kind, Spartan | Knee) {
            return None;
        }
        let s = self.clock.strike();
        let weight = self.clock.windup() * (1. - self.clock.follow());
        let knee = self.point(Vec3::new(0.19, 0.29, 0.42));
        let ankle = self.point(Vec3::new(0.18, -0.14, 0.12));
        let (end_knee, end_ankle) = if self.kind == Spartan {
            (
                self.point(Vec3::new(0.12, 0.23, 0.72)),
                self.contact() - self.forward * 0.08,
            )
        } else {
            (self.contact(), self.point(Vec3::new(0.17, 0.01, 0.35)))
        };
        Some((knee.lerp(end_knee, s), ankle.lerp(end_ankle, s), weight))
    }
}
