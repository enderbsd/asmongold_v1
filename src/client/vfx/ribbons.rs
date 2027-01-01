//! Luminous claw motion trails and expanding ground shockwave rings.

use super::{SpawnShockwave, SpawnTrail};
use crate::arena::{Kit, YELLOW};
use bevy::{prelude::*, time::Real};

#[derive(Component)]
pub struct TrailSegment {
    life: f32,
    max_life: f32,
    base_scale: Vec3,
}

#[derive(Component)]
pub struct ShockwaveShard {
    center: Vec3,
    dir: Vec3,
    max_radius: f32,
    life: f32,
    max_life: f32,
}

pub fn update_ribbons(
    time: Res<Time<Real>>,
    kit: Res<Kit>,
    mut commands: Commands,
    mut rings: MessageReader<SpawnShockwave>,
    mut trail_reqs: MessageReader<SpawnTrail>,
    mut trails: Query<(Entity, &mut Transform, &mut TrailSegment), Without<ShockwaveShard>>,
    mut shards: Query<(Entity, &mut Transform, &mut ShockwaveShard), Without<TrailSegment>>,
) {
    let kit = kit.into_inner();
    for trail in trail_reqs.read() {
        let delta = trail.to - trail.from;
        let len = delta.length();
        if len < 0.08 || len > 4.5 {
            continue;
        }
        let dir = delta / len;
        let base_scale = Vec3::new(trail.width, len + 0.08, trail.width * 0.45);
        commands.spawn((
            kit.part(
                &kit.cube,
                trail.color,
                Transform::from_translation((trail.from + trail.to) * 0.5)
                    .with_rotation(Quat::from_rotation_arc(Vec3::Y, dir))
                    .with_scale(base_scale),
            ),
            TrailSegment {
                life: 0.22,
                max_life: 0.22,
                base_scale,
            },
        ));
    }

    for ring in rings.read() {
        let segments: u8 = 18;
        for idx in 0..segments {
            let angle = f32::from(idx) * std::f32::consts::TAU / f32::from(segments);
            let dir = Vec3::new(angle.cos(), 0., angle.sin());
            let paint = if idx % 2 == 0 { ring.color } else { YELLOW };
            commands.spawn((
                kit.part(
                    &kit.cube,
                    paint,
                    Transform::from_translation(ring.at.with_y(0.14))
                        .with_rotation(Quat::from_rotation_y(-angle)),
                ),
                ShockwaveShard {
                    center: ring.at.with_y(0.14),
                    dir,
                    max_radius: ring.max_radius,
                    life: 0.38,
                    max_life: 0.38,
                },
            ));
        }
    }

    let dt = time.into_inner().delta_secs().min(0.05);
    for (id, mut pose, mut trail) in &mut trails {
        trail.life -= dt;
        if trail.life <= 0. {
            commands.entity(id).despawn();
            continue;
        }
        let frac = (trail.life / trail.max_life).clamp(0., 1.);
        pose.scale = Vec3::new(
            trail.base_scale.x * frac,
            trail.base_scale.y * (0.4 + 0.6 * frac),
            trail.base_scale.z * frac,
        );
    }

    for (id, mut pose, mut shard) in &mut shards {
        shard.life -= dt;
        if shard.life <= 0. {
            commands.entity(id).despawn();
            continue;
        }
        let u = 1. - (shard.life / shard.max_life).clamp(0., 1.);
        let ease = 1. - (1. - u).powi(2);
        let radius = 0.6 + (shard.max_radius - 0.6) * ease;
        let fade = 1. - u;
        pose.translation = shard.center + shard.dir * radius;
        pose.scale = Vec3::new(0.24 * fade, 0.32 * fade, 0.42 + radius * 0.34);
    }
}
