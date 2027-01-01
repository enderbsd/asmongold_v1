//! Runtime hero and first-person gauntlet poses for combat finishers, Neo crouch, and flight.

use super::{Actor, Joint, Part};
use crate::vfx::condensation::Shoulders;
use crate::{
    player::{CameraRig, Player, PlayerInput, PlayerMotion},
    weapon::{Action, RipState},
};
use bevy::prelude::*;
use combat::FlightPhase;

fn shoulder(side: f32) -> Vec3 {
    Vec3::new(side * 0.314, 0.38, -0.04)
}

fn limb(a: Vec3, b: Vec3) -> Transform {
    let line = b - a;
    let dir = line.try_normalize().unwrap_or(Vec3::Y);
    Transform::from_translation((a + b) * 0.5)
        .with_rotation(Quat::from_rotation_arc(Vec3::Y, dir))
        .with_scale(Vec3::new(1., line.length() + 0.06, 1.))
}

struct RigPose {
    hero: Transform,
    torso: Transform,
    crouch: f32,
    land: f32,
    flight_blend: f32,
    elapsed: f32,
}

fn compute_pose(
    pos: Vec3,
    facing: Quat,
    motion: &PlayerMotion,
    action: Option<Action>,
    elapsed: f32,
) -> RigPose {
    let crouch = motion.flight.crouch_weight();
    let land = motion.flight.landing_weight();
    let speed_horiz = motion.speed.xz().length();
    let flight_blend = match motion.flight.phase {
        FlightPhase::Flying { .. } => (speed_horiz / 8.0).clamp(0., 1.),
        _ => 0.,
    };
    let (body_y_off, body_pitch, body_roll) = match motion.flight.phase {
        FlightPhase::Takeoff { .. } => (0.05, 0.06, 0.),
        FlightPhase::Flying { bank, .. } => {
            let vel_pitch = motion.speed.y.atan2(speed_horiz.max(1.0)).clamp(-0.6, 0.6);
            let hover_bob = (1. - flight_blend) * (elapsed * 2.8).sin() * 0.07;
            (
                hover_bob,
                (-1.12 + vel_pitch * 0.62) * flight_blend,
                bank * (0.45 + 0.55 * flight_blend),
            )
        }
        _ => (-0.42 * crouch - 0.30 * land, 0., 0.),
    };
    let hero = Transform::from_translation(pos + Vec3::Y * body_y_off)
        .with_rotation(facing * Quat::from_euler(EulerRot::YXZ, 0., body_pitch, body_roll));
    let lean = if motion.dash.active() {
        -0.34
    } else if crouch > 0.01 {
        -0.50 * crouch
    } else if land > 0.01 {
        -0.32 * land
    } else {
        0.
    };
    let torso = Transform::from_rotation(Quat::from_euler(EulerRot::YXZ, 0.36 * crouch, lean, 0.));
    RigPose {
        hero,
        torso: action.map_or(torso, Action::torso),
        crouch,
        land,
        flight_blend,
        elapsed,
    }
}

fn rest_fist(fp: bool, side: f32, sway: f32, motion: &PlayerMotion, pose: &RigPose) -> Vec3 {
    if fp {
        let mut base = Vec3::new(side * 0.32, -0.29 + 0.014 * sway, -0.48);
        if pose.crouch > 0.01 {
            let vibe = motion.flight.charge_progress() * (pose.elapsed * 44.).sin() * 0.012;
            base = base.lerp(Vec3::new(side * 0.25 + vibe, -0.37, -0.38), pose.crouch);
        } else if matches!(motion.flight.phase, FlightPhase::Takeoff { .. }) {
            base = Vec3::new(side * 0.36, -0.36, -0.32);
        } else if matches!(motion.flight.phase, FlightPhase::Flying { .. }) {
            let superman = if side > 0. {
                Vec3::new(0.20, -0.18, -0.66)
            } else {
                Vec3::new(-0.34, -0.36, -0.34)
            };
            base = base.lerp(superman, pose.flight_blend);
        }
        return base;
    }
    let mut base = Vec3::new(side * 0.33, 0.42, -0.44);
    if pose.crouch > 0.01 {
        let neo = if side < 0. {
            Vec3::new(-0.28, 0.12, -0.34)
        } else {
            Vec3::new(0.46, 0.18, 0.36)
        };
        base = base.lerp(neo, pose.crouch);
    } else if pose.land > 0.01 {
        base = base.lerp(Vec3::new(side * 0.48, 0.24, -0.26), pose.land);
    } else if matches!(motion.flight.phase, FlightPhase::Takeoff { .. }) {
        base = Vec3::new(side * 0.34, 0.05, 0.24);
    } else if matches!(motion.flight.phase, FlightPhase::Flying { .. }) {
        let hover = Vec3::new(side * 0.40, 0.26, -0.16);
        let superman = if side > 0. {
            Vec3::new(0.18, 0.72, -0.78)
        } else {
            Vec3::new(-0.34, 0.04, 0.24)
        };
        base = hover.lerp(superman, pose.flight_blend);
    }
    base
}

fn leg_transform(
    side: f32,
    sway: f32,
    tension: f32,
    motion: &PlayerMotion,
    pose: &RigPose,
) -> Transform {
    let pitch = if pose.crouch > 0.01 {
        if side < 0. {
            -0.68 * pose.crouch
        } else {
            0.92 * pose.crouch
        }
    } else if pose.land > 0.01 {
        -0.45 * pose.land
    } else if motion.flight.is_flying() {
        0.24 * pose.flight_blend
    } else {
        0.32 * sway + side * (0.14 + 0.18 * tension)
    };
    let splay = if motion.flight.is_flying() {
        side * 0.04
    } else {
        side * 0.08
    };
    Transform::from_xyz(side * 0.159, -0.015, 0.).with_rotation(Quat::from_euler(
        EulerRot::XYZ,
        pitch,
        0.,
        splay,
    ))
}

fn leg_pose(
    part: Part,
    base: Transform,
    hero: Transform,
    parent: Transform,
    kick: Option<(Vec3, Vec3, f32)>,
) -> Transform {
    let hip = hero.transform_point(base.translation);
    let leg = hero * base;
    let mut knee = leg.transform_point(Vec3::new(0., -0.39, -0.04));
    let mut ankle = leg.transform_point(Vec3::new(0., -0.74, -0.06));
    let mut boot = leg.rotation;
    if let Some((k, a, w)) = kick {
        knee = knee.lerp(k, w);
        ankle = ankle.lerp(a, w);
        boot = boot.slerp(hero.rotation * Quat::from_rotation_x(1.12), w);
    }
    let local = |p: Vec3| parent.rotation.inverse() * (p - parent.translation);
    match part {
        Part::Thigh => limb(local(hip), local(knee)),
        Part::Shin => limb(local(knee), local(ankle)),
        _ => Transform::from_translation(local(ankle))
            .with_rotation(parent.rotation.inverse() * boot),
    }
}

pub fn animate_hero_rig(
    (input, motion, rip, rig): (
        Res<PlayerInput>,
        Res<PlayerMotion>,
        Res<RipState>,
        Res<CameraRig>,
    ),
    (fixed_time, virtual_time): (Res<Time<Fixed>>, Res<Time<Virtual>>),
    player: Single<&Transform, With<Player>>,
    mut shoulders: ResMut<Shoulders>,
    mut joints: Query<(&Joint, &mut Transform, &mut Visibility), Without<Player>>,
) {
    let input = input.into_inner();
    let motion = motion.into_inner();
    let action = rip.into_inner().active;
    let rig = rig.into_inner();
    let pos = motion.previous.lerp(
        player.into_inner().translation,
        fixed_time.into_inner().overstep_fraction(),
    );
    let weight = action.map_or(0., |a| a.clock.grip());
    let tension = action.map_or(0., |a| a.clock.tension()) * weight;
    let facing = action.map_or(input.facing(), |a| {
        input
            .facing()
            .slerp(Quat::from_rotation_arc(Vec3::NEG_Z, a.forward), weight)
    });
    let pose = compute_pose(
        pos,
        facing,
        motion,
        action,
        virtual_time.into_inner().elapsed_secs(),
    );
    let chest = pose.hero * pose.torso;
    shoulders.center = pos;
    shoulders.roots = [-1., 1.]
        .map(|side| chest.transform_point(shoulder(side) + Vec3::new(side * 0.085, 0., 0.045)));
    let hands = Transform::from_translation(rig.eye).with_rotation(rig.camera_rot);
    for (joint, mut transform, mut visibility) in &mut joints {
        let fp = joint.actor == Actor::Hands;
        let side = joint.side;
        let sway = motion.stride.sin() * side * (1. - weight);
        let parent = if fp { hands } else { chest };
        if matches!(joint.part, Part::Thigh | Part::Shin | Part::Boot) {
            let kick = action.and_then(|a| a.kick(side));
            *visibility = if fp && !kick.is_some_and(|(_, _, w)| w > 0.) {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            };
            *transform = leg_pose(
                joint.part,
                leg_transform(side, sway, tension, motion, &pose),
                pose.hero,
                if fp { hands } else { pose.hero },
                kick,
            );
            continue;
        }
        let rest = rest_fist(fp, side, sway, motion, &pose);
        let fist = action.map_or(rest, |a| {
            let grip = a.fist(side);
            rest.lerp(
                parent.rotation.inverse() * (grip - parent.translation),
                weight,
            )
        });
        let shoulder = shoulder(side);
        let elbow = if fp {
            Vec3::new(side * 0.43, -0.46, -0.09).lerp(fist, 0.28)
        } else {
            (shoulder + fist) * 0.5 + Vec3::new(side * 0.16, -0.18, 0.06)
        };
        let elbow = action.map_or(elbow, |a| {
            let target = a.elbow(side, parent.transform_point(elbow));
            parent.rotation.inverse() * (target - parent.translation)
        });
        *transform = match joint.part {
            Part::Body => {
                *visibility = if fp == rig.inside {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
                if fp { hands } else { pose.hero }
            }
            Part::Torso => pose.torso,
            Part::Fist => Transform::from_translation(fist)
                .with_rotation(Quat::from_rotation_y(side * (0.22 + 0.65 * weight)))
                .with_scale(Vec3::splat(if fp { 0.76 + 0.24 * weight } else { 1. })),
            Part::Upper => limb(shoulder, elbow),
            Part::Lower => limb(elbow, fist),
            Part::Head => action.map_or(Transform::IDENTITY, Action::head),
            Part::Thigh | Part::Shin | Part::Boot => unreachable!(),
        };
    }
}
