//! Neo-style levitating desert pebbles, expanding shockwave rings, and Superman flight streaks.

use super::{SpawnLevitate, SpawnShockwave, SpawnTrail};
use crate::arena::{Kit, OFFWHITE, SAND, TERRACOTTA};
use bevy::prelude::*;

#[derive(Component)]
pub struct LevitatePebble {
    center: Vec3,
    vel: Vec3,
    life: f32,
    max_life: f32,
    size: f32,
}

#[derive(Component)]
pub struct ShockwaveShard {
    origin: Vec3,
    dir: Vec3,
    max_radius: f32,
    arc_len: f32,
    life: f32,
    max_life: f32,
}

#[derive(Component)]
pub struct WindStreak {
    length: f32,
    width: f32,
    life: f32,
    max_life: f32,
}

pub fn update_levitate(
    time: Res<Time<Virtual>>,
    kit: Res<Kit>,
    mut seed: Local<u16>,
    mut commands: Commands,
    mut events: MessageReader<SpawnLevitate>,
    mut pebbles: Query<(Entity, &mut Transform, &mut LevitatePebble)>,
) {
    let kit = kit.into_inner();
    for ev in events.read() {
        for i in 0..ev.count {
            *seed = seed.wrapping_add(17).wrapping_mul(251);
            let fi = f32::from(*seed % 360) + f32::from(i) * 37.3;
            let angle = fi.to_radians();
            let dist = ev.radius * (0.28 + 0.72 * (fi * 1.37).sin().abs());
            let pos = Vec3::new(
                ev.at.x + angle.cos() * dist,
                ev.at.y + 0.06 + 0.14 * (fi * 2.1).cos().abs(),
                ev.at.z + angle.sin() * dist,
            );
            let size = 0.045 + 0.055 * (fi * 3.1).sin().abs();
            let max_life = 0.55 + 0.35 * (fi * 1.7).cos().abs();
            let paint = match i % 3 {
                0 => SAND,
                1 => TERRACOTTA,
                _ => OFFWHITE,
            };
            commands.spawn((
                kit.part(
                    &kit.stone,
                    paint,
                    Transform::from_translation(pos).with_scale(Vec3::splat(size)),
                ),
                LevitatePebble {
                    center: ev.at,
                    vel: Vec3::new(0., 1.45 + 1.4 * (fi * 2.3).sin().abs(), 0.),
                    life: max_life,
                    max_life,
                    size,
                },
            ));
        }
    }

    let dt = time.into_inner().delta_secs().min(0.05);
    for (id, mut pose, mut p) in &mut pebbles {
        p.life -= dt;
        // Subtle inward gravity-well swirl as stones float upward.
        let radial = (pose.translation - p.center).with_y(0.);
        let swirl = Vec3::new(-radial.z, 0., radial.x).normalize_or_zero() * 0.75;
        let pull = -radial.normalize_or_zero() * 0.35;
        p.vel.y += 1.6 * dt;
        pose.translation += (p.vel + swirl + pull) * dt;
        pose.rotate_x(dt * 2.4);
        pose.rotate_y(dt * 3.1);
        let frac = (p.life / p.max_life).clamp(0., 1.);
        let scale = p.size * (1. - (1. - frac).powi(3));
        pose.scale = Vec3::splat(scale);
        if p.life <= 0. {
            commands.entity(id).despawn();
        }
    }
}

pub fn update_shockwaves(
    time: Res<Time<Virtual>>,
    kit: Res<Kit>,
    mut commands: Commands,
    mut events: MessageReader<SpawnShockwave>,
    mut shards: Query<(Entity, &mut Transform, &mut ShockwaveShard)>,
) {
    let kit = kit.into_inner();
    for ev in events.read() {
        let count = ev.shards.max(8);
        let arc = std::f32::consts::TAU / f32::from(count);
        for i in 0..count {
            let angle = f32::from(i) * arc;
            let dir = Vec3::new(angle.cos(), 0., angle.sin());
            let rot = Quat::from_rotation_y(-angle);
            let max_life = 0.34;
            commands.spawn((
                kit.part(
                    &kit.cube,
                    ev.color,
                    Transform::from_translation(ev.at + dir * 0.5)
                        .with_rotation(rot)
                        .with_scale(Vec3::new(0.24, 0.08, 0.4)),
                ),
                ShockwaveShard {
                    origin: ev.at,
                    dir,
                    max_radius: ev.max_radius,
                    arc_len: arc * 0.92,
                    life: max_life,
                    max_life,
                },
            ));
        }
    }

    let dt = time.into_inner().delta_secs().min(0.05);
    for (id, mut pose, mut s) in &mut shards {
        s.life -= dt;
        let t = 1. - (s.life / s.max_life).clamp(0., 1.);
        let ease = 1. - (1. - t).powi(3);
        let radius = 0.55 + (s.max_radius - 0.55) * ease;
        let fade = (1. - t).max(0.);
        pose.translation = s.origin + s.dir * radius + Vec3::Y * (0.06 + 0.22 * t);
        pose.scale = Vec3::new(
            (0.32 * fade).max(0.01),
            (0.14 * fade).max(0.01),
            (radius * s.arc_len).max(0.12),
        );
        if s.life <= 0. {
            commands.entity(id).despawn();
        }
    }
}

pub fn update_trails(
    time: Res<Time<Virtual>>,
    kit: Res<Kit>,
    mut commands: Commands,
    mut events: MessageReader<SpawnTrail>,
    mut streaks: Query<(Entity, &mut Transform, &mut WindStreak)>,
) {
    let kit = kit.into_inner();
    for ev in events.read() {
        let seg = ev.to - ev.from;
        let length = seg.length();
        if length < 0.05 {
            continue;
        }
        let dir = seg / length;
        let max_life = 0.22;
        commands.spawn((
            kit.part(
                &kit.cube,
                ev.color,
                Transform::from_translation((ev.from + ev.to) * 0.5)
                    .with_rotation(Quat::from_rotation_arc(Vec3::Y, dir))
                    .with_scale(Vec3::new(ev.width, length, ev.width)),
            ),
            WindStreak {
                length,
                width: ev.width,
                life: max_life,
                max_life,
            },
        ));
    }

    let dt = time.into_inner().delta_secs().min(0.05);
    for (id, mut pose, mut s) in &mut streaks {
        s.life -= dt;
        let frac = (s.life / s.max_life).clamp(0., 1.);
        let w = (s.width * frac).max(0.005);
        pose.scale = Vec3::new(w, s.length * (0.5 + 0.5 * frac), w);
        if s.life <= 0. {
            commands.entity(id).despawn();
        }
    }
}
