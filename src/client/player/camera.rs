//! Unified first-person and third-person camera, rip zoom, spring kick, and reticle raycast aim.

use super::{EYES, Player, PlayerInput, PlayerMotion};
use crate::{
    physics::{GROUP_MONSTER, GROUP_WORLD},
    schedule::WorldCamera,
    weapon::WeaponState,
};
use bevy::{prelude::*, time::Real};
use bevy_rapier3d::prelude::*;
use combat::{RipPhase, rip_phase};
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
    pub aim_point: Vec3,
    pub aim_dir: Vec3,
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
    mut rig: ResMut<CameraRig>,
    mut kicks: MessageReader<CameraKick>,
) {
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
    (input, motion, weapon, fov): (
        Res<PlayerInput>,
        Res<PlayerMotion>,
        Res<WeaponState>,
        Res<Fov>,
    ),
    time: Res<Time<Fixed>>,
    observer: (ReadRapierContext, Single<&Transform, With<Player>>),
    mut camera: WorldCameraQuery<'_, '_>,
    mut rig: ResMut<CameraRig>,
) {
    let input = input.into_inner();
    let motion = motion.into_inner();
    let weapon = weapon.into_inner();
    let (physics, body) = observer;
    let position = motion.previous.lerp(
        body.into_inner().translation,
        time.into_inner().overstep_fraction(),
    );
    let eye = position + Vec3::Y * EYES;
    let look = input.facing() * Quat::from_rotation_x(input.pitch);
    let side = if input.left_shoulder { -1. } else { 1. };

    let (rip_zoom, rip_tremor) = weapon.rip.map_or((0., Vec3::ZERO), |r| {
        let zoom = match rip_phase(r.progress) {
            (RipPhase::Clamp, u) => u,
            (RipPhase::Tug, _) => 1.0,
            (RipPhase::Snap, u) => 1.0 - u,
        };
        let t = r.progress * 65.;
        let shake = Vec3::new(t.sin() * 0.025, (t * 1.3).cos() * 0.022, 0.) * zoom;
        (zoom, shake)
    });

    let arm = look
        * Vec3::new(
            side * (1.48 - 0.30 * rip_zoom),
            1.12 - 0.20 * rip_zoom,
            3.05 - 1.08 * rip_zoom,
        );

    let mut fraction = 1.;
    let world_ctx = physics.single().ok();
    if !input.first_person
        && let Some(ref world) = world_ctx
        && let Some((_, impact)) = world.cast_shape(
            eye,
            Quat::IDENTITY,
            arm,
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
    let rip_fov = -4.5 * rip_zoom;
    if let Projection::Perspective(ref mut persp) = **projection {
        persp.fov = (base_fov + rig.fov_boost + rip_fov).to_radians();
    }

    let fp_lean = look * Vec3::new(0., -0.05 * rip_zoom, -0.32 * rip_zoom);
    let cam_pos = if rig.inside {
        eye + fp_lean + rig.shake_offset * 0.45 + rip_tremor
    } else {
        eye + arm * fraction + rig.shake_offset + rip_tremor
    };
    let cam_rot = if rig.inside {
        look
    } else {
        let forward_target = eye + look * Vec3::new(0., -0.08, -14.);
        Transform::from_translation(cam_pos)
            .looking_at(forward_target, Vec3::Y)
            .rotation
    };
    **view = Transform::from_translation(cam_pos).with_rotation(cam_rot);

    let cam_forward = cam_rot * Vec3::NEG_Z;
    let aim_dist = world_ctx
        .and_then(|world| {
            world.cast_ray(
                cam_pos,
                cam_forward,
                22.,
                false,
                QueryFilter::default().groups(CollisionGroups::new(
                    Group::ALL,
                    GROUP_WORLD | GROUP_MONSTER,
                )),
            )
        })
        .map_or(14., |(_, toi)| toi.max(1.8));
    rig.eye = eye + fp_lean;
    rig.camera_rot = cam_rot;
    rig.aim_dir = cam_forward;
    rig.aim_point = cam_pos + cam_forward * aim_dist;
}
