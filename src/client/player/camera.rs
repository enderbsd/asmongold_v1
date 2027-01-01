//! Shoulder and first-person camera with real-time framing and an impact spring.

use super::{EYES, Player, PlayerInput, PlayerMotion};
use crate::{physics::GROUP_WORLD, schedule::WorldCamera, weapon::RipState};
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
}

impl CameraRig {
    pub fn reset_feedback(&mut self) {
        self.shake_offset = Vec3::ZERO;
        self.shake_vel = Vec3::ZERO;
        self.fov_boost = 0.;
    }
}

pub fn step_camera_feedback(
    real_time: Res<Time<Real>>,
    state: Res<crate::schedule::MatchState>,
    mut rig: ResMut<CameraRig>,
    mut kicks: MessageReader<CameraKick>,
) {
    if !state.into_inner().active {
        return;
    }
    for kick in kicks.read() {
        rig.shake_vel += kick.dir * (kick.strength * 18.) + Vec3::Y * (kick.strength * 4.);
        rig.fov_boost = (rig.fov_boost + kick.fov_deg).min(11.0);
    }
    let dt = real_time.into_inner().delta_secs().min(0.05);
    let accel = -170. * rig.shake_offset - 20. * rig.shake_vel;
    rig.shake_vel += accel * dt;
    let vel = rig.shake_vel;
    rig.shake_offset += vel * dt;
    rig.fov_boost = (rig.fov_boost - dt * 26.).max(0.);
}

type WorldCameraQuery<'w, 's> = Single<
    'w,
    's,
    (&'static mut Transform, &'static mut Projection),
    (With<WorldCamera>, Without<Player>),
>;

pub fn update_camera(
    (input, motion, rip, fov): (Res<PlayerInput>, Res<PlayerMotion>, Res<RipState>, Res<Fov>),
    time: Res<Time<Fixed>>,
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
        time.into_inner().overstep_fraction(),
    );
    let eye = position + Vec3::Y * EYES;
    let look = input.facing() * Quat::from_rotation_x(input.pitch);
    let side = if input.left_shoulder { -1. } else { 1. };

    let zoom = action.map_or(0., |a| a.clock.zoom());
    let weight = action.map_or(0., |a| a.clock.grip());
    let normal = look * Vec3::new(side * 1.48, 1.12, 3.05);
    let boom = action.map_or(normal, |a| {
        let arc = Quat::from_rotation_y(side * 12_f32.to_radians() * zoom);
        let facing = Quat::from_rotation_arc(Vec3::NEG_Z, a.forward);
        normal.lerp(
            arc * facing * Vec3::new(side * 1.48, 0.65, 2.5 - zoom),
            weight,
        )
    }) + rig.shake_offset;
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
        persp.fov = (base_fov + rig.fov_boost - 10. * zoom)
            .max(20.)
            .to_radians();
    }
    let pos = if rig.inside {
        eye + look * Vec3::new(side * 0.07, -0.04, -0.09) * zoom + rig.shake_offset * 0.45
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
    let rotation = action.map_or(base, |a| base.slerp(aim(a.focus()), weight));
    **view = Transform::from_translation(pos).with_rotation(rotation);
    rig.eye = pos;
    rig.camera_rot = rotation;
}
