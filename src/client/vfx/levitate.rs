//! Neo-style gravity-distortion pebbles slowly levitating around the charging hero.

use super::SpawnLevitate;
use crate::{
    kit::{Kit, OFFWHITE, SAND, TERRACOTTA},
    schedule::ArenaScoped,
};
use bevy::prelude::*;

#[derive(Component)]
pub struct LevitatePebble {
    center: Vec3,
    vel: Vec3,
    life: f32,
    max_life: f32,
    size: f32,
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
                ArenaScoped,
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
        let radial = (pose.translation - p.center).with_y(0.);
        let swirl = Vec3::new(-radial.z, 0., radial.x).normalize_or_zero() * 0.75;
        let pull = -radial.normalize_or_zero() * 0.35;
        p.vel.y += 1.6 * dt;
        pose.translation += (p.vel + swirl + pull) * dt;
        pose.rotate_x(dt * 2.4);
        pose.rotate_y(dt * 3.1);
        let frac = (p.life / p.max_life).clamp(0., 1.);
        pose.scale = Vec3::splat(p.size * (1. - (1. - frac).powi(3)));
        if p.life <= 0. {
            commands.entity(id).despawn();
        }
    }
}
