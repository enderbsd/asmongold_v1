//! Expanding ground-hugging shockwave rings for charge pulses, takeoff booms, and landings.

use super::SpawnShockwave;
use crate::{kit::Kit, schedule::ArenaScoped};
use bevy::prelude::*;

#[derive(Component)]
pub struct ShockwaveShard {
    origin: Vec3,
    dir: Vec3,
    max_radius: f32,
    arc_len: f32,
    life: f32,
    max_life: f32,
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
                ArenaScoped,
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
