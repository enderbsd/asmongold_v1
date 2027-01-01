//! Shoulder and first-person camera with event-driven impact springs, flight banking, and framing.

use super::{EYES, Player, PlayerInput, PlayerMotion};
use crate::{
    events::{BlitzHitEvent, DashEvent, FlightEvent, RipEvent},
    physics::GROUP_WORLD,
    schedule::{MatchState, WorldCamera},
    weapon::{Action, RipState},
};
use bevy::{ecs::system::SystemParam, prelude::*, time::Real};
use bevy_rapier3d::prelude::*;
use menu::fov::Fov;

#[derive(Resource, Clone, Copy, Debug)]
pub struct CameraConfig {
    pub shoulder_boom: Vec3,
    pub crouch_boom: Vec3,
    pub flight_boom: Vec3,
    pub boost_extra_z: f32,
    pub flight_fov_deg: f32,
    pub boost_fov_deg: f32,
    pub crouch_fov_deg: f32,
    pub spring_stiffness: f32,
    pub spring_damping: f32,
}

impl Default for CameraConfig {
    fn default() -> Self {
        Self {
            shoulder_boom: Vec3::new(1.48, 1.12, 3.05),
            crouch_boom: Vec3::new(1.30, 0.72, 2.55),
            flight_boom: Vec3::new(0.92, 1.05, 3.85),
            boost_extra_z: 0.55,
            flight_fov_deg: 5.5,
            boost_fov_deg: 11.5,
            crouch_fov_deg: -4.5,
            spring_stiffness: 170.0,
            spring_damping: 20.0,
        }
    }
}

/// Seconds to glide between over the shoulder and first person.
const VIEW_SWITCH_SECS: f32 = 0.35;

#[derive(Resource, Default)]
pub struct CameraRig {
    /// The camera sits in the hero's head: show the first-person hands, not the body.
    pub inside: bool,
    /// How far the glide into first person has come: 0 over the shoulder, 1 through the eyes.
    pub view: f32,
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

    fn kick(&mut self, dir: Vec3, strength: f32, fov_deg: f32) {
        self.shake_vel += dir * (strength * 18.) + Vec3::Y * (strength * 4.);
        self.fov_boost = (self.fov_boost + fov_deg).min(13.0);
    }
}

#[derive(SystemParam)]
pub struct FeedbackEvents<'w, 's> {
    flight: MessageReader<'w, 's, FlightEvent>,
    dash: MessageReader<'w, 's, DashEvent>,
    blitz: MessageReader<'w, 's, BlitzHitEvent>,
    rip: MessageReader<'w, 's, RipEvent>,
}

pub fn step_camera_feedback(
    real_time: Res<Time<Real>>,
    (state, motion, config): (Res<MatchState>, Res<PlayerMotion>, Res<CameraConfig>),
    mut rig: ResMut<CameraRig>,
    mut events: FeedbackEvents<'_, '_>,
) {
    if !state.into_inner().active {
        return;
    }
    let motion = motion.into_inner();
    let cfg = *config.into_inner();
    for ev in events.flight.read() {
        match *ev {
            FlightEvent::ChargePulse { .. } => rig.kick(Vec3::NEG_Y, 0.08, 1.4),
            FlightEvent::TakeoffBoom { .. } => rig.kick(Vec3::Y, 0.34, 8.5),
            FlightEvent::Landed { heavy, .. } => {
                rig.kick(
                    Vec3::NEG_Y,
                    if heavy { 0.24 } else { 0.11 },
                    if heavy { 3.5 } else { 1.2 },
                );
            }
            FlightEvent::ChargeStarted { .. } => {}
        }
    }
    for _ in events.dash.read() {
        rig.kick(Vec3::ZERO, 0., 4.5);
    }
    for hit in events.blitz.read() {
        rig.kick(-hit.dir.normalize_or_zero(), 0.16, 2.2);
    }
    for ev in events.rip.read() {
        match *ev {
            RipEvent::Snapped { forward, .. } => rig.kick(-forward, 0.15, 2.2),
            RipEvent::Impact { linear, kick, .. } => {
                rig.kick(-linear.normalize_or_zero(), kick, 5.5);
            }
            RipEvent::Grabbed | RipEvent::Struggled | RipEvent::ArmReleased => {}
        }
    }

    let dt = real_time.into_inner().delta_secs().min(0.05);
    let accel = -cfg.spring_stiffness * rig.shake_offset - cfg.spring_damping * rig.shake_vel;
    rig.shake_vel += accel * dt;
    let vel = rig.shake_vel;
    rig.shake_offset += vel * dt;
    rig.fov_boost = (rig.fov_boost - dt * 26.).max(0.);

    let target_flight_fov = if motion.flight.is_boosted() {
        cfg.boost_fov_deg
    } else if motion.flight.is_flying() {
        cfg.flight_fov_deg
    } else {
        cfg.crouch_fov_deg * motion.flight.crouch_weight()
    };
    rig.flight_fov += (target_flight_fov - rig.flight_fov) * (7.5 * dt).min(1.);
}

type WorldCameraQuery<'w, 's> = Single<
    'w,
    's,
    (&'static mut Transform, &'static mut Projection),
    (With<WorldCamera>, Without<Player>),
>;

fn action_boom(action: Action) -> Vec3 {
    let [entry, hit, exit] = action.kind.spec().camera;
    let arc = entry
        .lerp(
            hit,
            0.38 * action.clock.windup() + 0.62 * action.clock.strike(),
        )
        .lerp(exit, action.clock.follow());
    let (sin, cos) = arc.x.to_radians().sin_cos();
    action.vector(Vec3::new(sin * arc.z, arc.y, 0.82 - cos * arc.z))
}

fn action_first_person_offset(action: Action) -> Vec3 {
    use combat::FinisherKind::{
        Backhand, Clothesline, DoublePalm, Executioner, Hammer, Haymaker, Headbutt, Knee, Spartan,
        Uppercut,
    };
    let shift = match action.kind {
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
    action.vector(shift)
        * (action.clock.strike() - 0.45 * action.clock.windup())
        * action.clock.grip()
}

pub fn update_camera(
    (input, motion, rip, fov, config): (
        Res<PlayerInput>,
        Res<PlayerMotion>,
        Res<RipState>,
        Res<Fov>,
        Res<CameraConfig>,
    ),
    (fixed_time, virtual_time, real_time): (Res<Time<Fixed>>, Res<Time<Virtual>>, Res<Time<Real>>),
    observer: (ReadRapierContext, Single<&Transform, With<Player>>),
    mut camera: WorldCameraQuery<'_, '_>,
    mut rig: ResMut<CameraRig>,
) {
    let input = input.into_inner();
    let motion = motion.into_inner();
    let action = rip.into_inner().active;
    let cfg = *config.into_inner();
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
    let mirrored = |v: Vec3| Vec3::new(v.x * side, v.y, v.z);
    let base_boom = if flying {
        let extra_z = if motion.flight.is_boosted() {
            cfg.boost_extra_z
        } else {
            0.
        };
        mirrored(cfg.flight_boom) + Vec3::new(0., 0., extra_z)
    } else {
        mirrored(cfg.shoulder_boom).lerp(mirrored(cfg.crouch_boom), crouch)
    };
    let normal = look * base_boom;
    let boom =
        action.map_or(normal, |a| normal.lerp(action_boom(a), weight)) + rig.shake_offset + tremor;
    let mut fraction = 1.;
    if let Ok(world) = physics.single()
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
    let toward = if input.first_person { 1. } else { -1. };
    let step = real_time.into_inner().delta_secs().min(0.05) / VIEW_SWITCH_SECS;
    rig.view = (rig.view + toward * step).clamp(0., 1.);
    // A wall too close behind puts the camera in the head at once.
    let near = if fraction < 0.28 {
        1.
    } else {
        // Smoothstep: ease out of one view and into the other.
        rig.view * rig.view * 2_f32.mul_add(-rig.view, 3.)
    };
    rig.inside = near > 0.9;
    let (ref mut view, ref mut projection) = *camera;
    let base_fov = fov.0 + 6. * near;
    if let Projection::Perspective(ref mut persp) = **projection {
        persp.fov = (base_fov + rig.fov_boost + rig.flight_fov
            - action.map_or(0., |a| a.kind.spec().zoom)
                * zoom
                * (1. - action.map_or(0., |a| a.clock.follow()) * 0.65))
            .max(20.)
            .to_radians();
    }
    let through = eye
        + action.map_or(Vec3::ZERO, action_first_person_offset)
        + rig.shake_offset * 0.45
        + tremor;
    let pos = (eye + boom * fraction).lerp(through, near);
    let aim = |target| {
        Transform::from_translation(pos)
            .looking_at(target, Vec3::Y)
            .rotation
    };
    let base = aim(eye + look * Vec3::new(0., -0.12, -4.5)).slerp(look, near);
    let bank = Quat::from_rotation_z(motion.flight.bank_angle() * (0.16 + 0.12 * near));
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
