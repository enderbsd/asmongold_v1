//! Normal-aligned 3D particle bursts and bouncing debris fragments.

use super::SpawnBurst;
use crate::{
    kit::{Kit, YELLOW},
    schedule::ArenaScoped,
};
use bevy::prelude::*;

#[derive(Component)]
pub struct Debris {
    vel: Vec3,
    life: f32,
    max_life: f32,
    size: f32,
}

pub fn update_particles(
    time: Res<Time<Virtual>>,
    kit: Res<Kit>,
    mut commands: Commands,
    mut bursts: MessageReader<SpawnBurst>,
    mut fragments: Query<(Entity, &mut Transform, &mut Debris)>,
) {
    let kit = kit.into_inner();
    for burst in bursts.read() {
        let normal = burst.normal.try_normalize().unwrap_or(Vec3::Y);
        let tangent = if normal.y.abs() < 0.9 {
            Vec3::Y
        } else {
            Vec3::X
        };
        let u = normal.cross(tangent).normalize();
        let v = normal.cross(u).normalize();
        for i in 0..burst.count {
            let fi = f32::from(i);
            let azimuth = fi * 2.399_963_1;
            let spread = 0.25 + 0.72 * ((fi + 0.5) / f32::from(burst.count.max(1)));
            let dir = (normal * (1. - spread * 0.45)
                + (u * azimuth.cos() + v * azimuth.sin()) * spread
                + Vec3::Y * 0.30)
                .normalize();
            let speed = burst.speed * (0.55 + 0.65 * (fi * 3.17).sin().abs());
            let max_life = 0.38 + 0.26 * (fi * 1.91).cos().abs();
            let size = 0.09 + 0.06 * (fi * 2.7).sin().abs();
            let paint = if i % 3 == 0 { YELLOW } else { burst.color };
            commands.spawn((
                ArenaScoped,
                kit.part(
                    &kit.cube,
                    paint,
                    Transform::from_translation(burst.at).with_scale(Vec3::splat(size)),
                ),
                Debris {
                    vel: dir * speed,
                    life: max_life,
                    max_life,
                    size,
                },
            ));
        }
    }

    let dt = time.into_inner().delta_secs().min(0.05);
    for (id, mut pose, mut debris) in &mut fragments {
        debris.vel.y -= dt * 16.;
        debris.life -= dt;
        pose.translation += debris.vel * dt;
        if pose.translation.y < 0.04 {
            pose.translation.y = 0.04;
            debris.vel.y = debris.vel.y.abs() * 0.35;
            debris.vel.x *= 0.7;
            debris.vel.z *= 0.7;
        }
        pose.rotate_x(dt * 11.);
        pose.rotate_z(dt * 7.);
        let frac = (debris.life / debris.max_life).clamp(0., 1.);
        pose.scale = Vec3::splat(debris.size * frac);
        if debris.life <= 0. {
            commands.entity(id).despawn();
        }
    }
}
