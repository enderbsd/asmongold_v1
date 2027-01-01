//! High-speed aerodynamic contrails behind the flying hero.

use super::SpawnTrail;
use crate::{kit::Kit, schedule::ArenaScoped};
use bevy::prelude::*;

#[derive(Component)]
pub struct WindStreak {
    length: f32,
    width: f32,
    life: f32,
    max_life: f32,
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
            ArenaScoped,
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
