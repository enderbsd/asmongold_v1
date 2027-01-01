//! Shoulder and first-person camera with real-time framing, flight banking, and impact spring.

use super::{EYES, Player, PlayerInput, PlayerMotion};
use crate::{
    physics::GROUP_WORLD,
    schedule::WorldCamera,
    weapon::{Action, RipState},
};
use bevy::{prelude::*, time::Real};
use bevy_rapier3d::prelude::*;
use menu::fov::Fov;

#[derive(Message, Clone, Copy, Debug)]
pub struct CameraKick {
    pub dir: Vec3,
    pub strength: f32,
    pub fov_deg: f32,
}

impl CameraKick {
    #[must_use]
    pub const fn new(dir: Vec3, strength: f32, fov_deg: f32) -> Self {
        Self {
            dir,
            strength,
            fov_deg,
        }
    }

    #[must_use]
    pub const fn fov_only(fov_deg: f32) -> Self {
        Self {
            dir: Vec3::ZERO,
            strength: 0.,
            fov_deg,
        }
    }
}

#[derive(Resource, Default)]
pub struct CameraRig {
    pub inside: bool,
    pub eye: Vec3,
    pub camera_rot: Quat,
    pub shake_offset: Vec3,
    pub shake_vel: Vec3,
    pub fov_boost: f32,
    pub flight_fov: f32,
}

impl CameraRig {
    pub fn reset_feedback(&mut self) {
        self.shake_offset = Vec3::ZERO;
        self.shake_vel = Vec3::ZERO;
        self.fov_boost = 0.;
        self.flight_fov = 0.;
    }
}

pub fn step_camera_feedback(
    real_time: Res<Time<Real>>,
    (state, motion): (Res<crate::schedule::MatchState>, Res<PlayerMotion>),
    mut rig: ResMut<CameraRig>,
    mut kicks: MessageReader<CameraKick>,
) {
    if !state.into_inner().active {
        return;
    }
    let motion = motion.into_inner();
    for kick in kicks.read() {
        rig.shake_vel += kick.dir * (kick.strength * 18.) + Vec3::Y * (kick.strength * 4.);
        rig.fov_boost = (rig.fov_boost + kick.fov_deg).min(13.0);
    }
    let dt = real_time.into_inner().delta_secs().min(0.05);
    let accel = -170. * rig.shake_offset - 20. * rig.shake_vel;
    rig.shake_vel += accel * dt;
    let vel = rig.shake_vel;
    rig.shake_offset += vel * dt;
    rig.fov_boost = (rig.fov_boost - dt * 26.).max(0.);

    let target_flight_fov = if motion.flight.is_boosted() {
        11.5
    } else if motion.flight.is_flying() {
        5.5
    } else {
        -4.5 * motion.flight.crouch_weight()
    };
    rig.flight_fov += (target_flight_fov - rig.flight_fov) * (7.5 * dt).min(1.);
}

type WorldCameraQuery<'w, 's> = Single<
    'w,
    's,
    (&'static mut Transform, &'static mut Projection),
    (With<WorldCamera>, Without<Player>),
>;

impl Action {
    fn boom(self) -> Vec3 {
        let [entry, hit, exit] = self.kind.spec().camera;
        let arc = entry
            .lerp(hit, 0.38 * self.clock.windup() + 0.62 * self.clock.strike())
            .lerp(exit, self.clock.follow());
        let (sin, cos) = arc.x.to_radians().sin_cos();
        self.vector(Vec3::new(sin * arc.z, arc.y, 0.82 - cos * arc.z))
    }

    fn first_person_offset(self) -> Vec3 {
        use combat::FinisherKind::{
            Backhand, Clothesline, DoublePalm, Executioner, Hammer, Haymaker, Headbutt, Knee,
            Spartan, Uppercut,
        };
        let shift = match self.kind {
            Uppercut => Vec3::new(-0.1, 0.18, 0.06),
            Spartan => Vec3::new(-0.16, 0.04, -0.15),
            Backhand => Vec3::new(-0.22, 0., -0.08),
            Headbutt => Vec3::new(0., -0.09, 0.16),
            Hammer => Vec3::new(0.11, -0.17, 0.04),
            Haymaker => Vec3::new(0.20, 0.04, 0.06),
            Knee => Vec3::new(-0.14, 0.1, -0.14),
            Clothesline => Vec3::new(-0.18, -0.06, 0.18),
            DoublePalm => Vec3::new(0., 0.08, -0.18),
            Executioner => Vec3::new(0.22, -0.06, 0.1),
        };
        self.vector(shift) * (self.clock.strike() - 0.45 * self.clock.windup()) * self.clock.grip()
    }
}

pub fn update_camera(
    (input, motion, rip, fov): (Res<PlayerInput>, Res<PlayerMotion>, Res<RipState>, Res<Fov>),
    (fixed_time, virtual_time): (Res<Time<Fixed>>, Res<Time<Virtual>>),
    observer: (ReadRapierContext, Single<&Transform, With<Player>>),
    mut camera: WorldCameraQuery<'_, '_>,
    mut rig: ResMut<CameraRig>,
) {
    let input = input.into_inner();
    let motion = motion.into_inner();
    let action = rip.into_inner().active;
    let (physics, body) = observer;
    let position = motion.previous.lerp(
        body.into_inner().translation,
        fixed_time.into_inner().overstep_fraction(),
    );
    let crouch = motion.flight.crouch_weight();
    let land = motion.flight.landing_weight();
    let flying = motion.flight.is_flying();
    let eye = position + Vec3::Y * (EYES - 0.42 * crouch - 0.30 * land);
    let look = input.facing() * Quat::from_rotation_x(input.pitch);
    let side = if input.left_shoulder { -1. } else { 1. };

    let elapsed = virtual_time.into_inner().elapsed_secs();
    let tremor = if crouch > 0.01 {
        let amp = 0.022 * crouch * motion.flight.charge_progress();
        Vec3::new((elapsed * 53.).sin(), (elapsed * 67.).cos(), 0.) * amp
    } else {
        Vec3::ZERO
    };

    let zoom = action.map_or(0., |a| a.clock.zoom());
    let weight = action.map_or(0., |a| a.clock.grip());
    let base_boom = if flying {
        let extra_z = if motion.flight.is_boosted() { 0.55 } else { 0. };
        Vec3::new(side * 0.92, 1.05, 3.85 + extra_z)
    } else {
        Vec3::new(side * 1.48, 1.12, 3.05).lerp(Vec3::new(side * 1.30, 0.72, 2.55), crouch)
    };
    let normal = look * base_boom;
    let boom = action.map_or(normal, |a| normal.lerp(a.boom(), weight)) + rig.shake_offset + tremor;
    let mut fraction = 1.;
    if !input.first_person
        && let Ok(world) = physics.single()
        && let Some((_, impact)) = world.cast_shape(
            eye,
            Quat::IDENTITY,
            boom,
            &Collider::ball(0.18),
            ShapeCastOptions::with_max_time_of_impact(1.),
            QueryFilter::default().groups(CollisionGroups::new(Group::ALL, GROUP_WORLD)),
        )
    {
        fraction = (impact.time_of_impact - 0.02).max(0.);
    }
    rig.inside = input.first_person || fraction < 0.28;
    let (ref mut view, ref mut projection) = *camera;
    let base_fov = if rig.inside { fov.0 + 6. } else { fov.0 };
    if let Projection::Perspective(ref mut persp) = **projection {
        persp.fov = (base_fov + rig.fov_boost + rig.flight_fov
            - action.map_or(0., |a| a.kind.spec().zoom)
                * zoom
                * (1. - action.map_or(0., |a| a.clock.follow()) * 0.65))
            .max(20.)
            .to_radians();
    }
    let pos = if rig.inside {
        eye + action.map_or(Vec3::ZERO, Action::first_person_offset)
            + rig.shake_offset * 0.45
            + tremor
    } else {
        eye + boom * fraction
    };
    let aim = |target| {
        Transform::from_translation(pos)
            .looking_at(target, Vec3::Y)
            .rotation
    };
    let base = if rig.inside {
        look
    } else {
        aim(eye + look * Vec3::new(0., -0.12, -4.5))
    };
    let bank =
        Quat::from_rotation_z(motion.flight.bank_angle() * if rig.inside { 0.28 } else { 0.16 });
    let rotation = action.map_or(base * bank, |a| {
        let mut target = a.focus();
        if rig.inside {
            // Avoid turning through the victim during a point-blank blow.
            target += a.forward * (0.85 - (target - pos).dot(a.forward)).max(0.);
        }
        base.slerp(aim(target), weight)
    });
    **view = Transform::from_translation(pos).with_rotation(rotation);
    rig.eye = pos;
    rig.camera_rot = rotation;
}
