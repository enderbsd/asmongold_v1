//! A masked brute wearing the crystal kagune. The fan profile and timing
//! adapt claire-kagune/{shown/crystals.1,laws/crystals}.js from kagune-library.
mod geometry;

use super::MonsterState;
use crate::kit::{Kit, LIGHT};
use bevy::prelude::*;
use std::f32::consts::TAU;

const BLADES: usize = 11;

pub(crate) struct CrystalMeshes {
    body: Handle<Mesh>,
    leg: Handle<Mesh>,
    claw: Handle<Mesh>,
    blades: [Handle<Mesh>; 2],
    armor: Handle<StandardMaterial>,
    glass: Handle<StandardMaterial>,
}

impl CrystalMeshes {
    pub(crate) fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        Self {
            body: meshes.add(geometry::body()),
            leg: meshes.add(geometry::leg()),
            claw: meshes.add(geometry::claw()),
            blades: [false, true].map(|fork| meshes.add(geometry::blade(fork))),
            armor: materials.add(StandardMaterial {
                perceptual_roughness: 0.39,
                metallic: 0.24,
                ..default()
            }),
            glass: materials.add(StandardMaterial {
                perceptual_roughness: 0.18,
                metallic: 0.28,
                emissive: LinearRgba::rgb(0.055, 0.012, 0.17),
                ..default()
            }),
        }
    }

    pub(super) fn attach_claw(&self, commands: &mut Commands, arm: Entity) {
        commands.spawn((
            Mesh3d(self.claw.clone()),
            MeshMaterial3d(self.armor.clone()),
            Transform::from_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
            ChildOf(arm),
        ));
    }
}

/// The blade entities belong to the moving torso, independent of its detachable arm.
#[derive(Component)]
pub struct CrystalKagune {
    pub blades: [Entity; BLADES * 2],
    offset: f32,
}

pub(super) fn spawn(
    commands: &mut Commands,
    kit: &Kit,
    torso: Entity,
    visual: Entity,
    offset: f32,
) -> (CrystalKagune, [Entity; 2]) {
    let assets = &kit.crystals;
    commands.spawn((
        Mesh3d(assets.body.clone()),
        MeshMaterial3d(assets.armor.clone()),
        ChildOf(torso),
    ));
    let legs = [-1., 1.].map(|side| {
        let eye = Transform::from_xyz(0.144 * side, 1.039, -0.412)
            .with_rotation(Quat::from_rotation_y(-side * 0.44) * Quat::from_rotation_z(side * 0.25))
            .with_scale(Vec3::new(0.112, 0.037, 0.028));
        commands.spawn((kit.part(&kit.stone, LIGHT, eye), ChildOf(torso)));
        commands
            .spawn((
                Mesh3d(assets.leg.clone()),
                MeshMaterial3d(assets.armor.clone()),
                Transform::from_xyz(side * 0.22, -0.46, 0.),
                ChildOf(visual),
            ))
            .id()
    });
    let blades = std::array::from_fn(|i| {
        commands
            .spawn((
                Mesh3d(assets.blades[(i % BLADES) % 2].clone()),
                MeshMaterial3d(assets.glass.clone()),
                ChildOf(torso),
            ))
            .id()
    });
    (CrystalKagune { blades, offset }, legs)
}

// Fold over 340 ms, hold for 140 ms, then snap past the resting angle and ring.
fn opening(t: f32) -> f32 {
    let close = t - 2.25;
    let snap = close - 0.48;
    if snap <= 0. {
        let u = (close / 0.34).clamp(0., 1.);
        1. - 0.90 * u * u * u * (u * (6. * u - 15.) + 10.)
    } else if snap < 0.13 {
        0.10 + 1.02 * (snap / 0.13).powf(1.5)
    } else {
        let decay = snap - 0.13;
        1. + 0.12 * (-4. * decay).exp() * (TAU * 1.7 * decay).cos()
    }
}

impl CrystalKagune {
    pub(super) fn animate(
        &self,
        time: f32,
        state: MonsterState,
        parts: &mut Query<&mut Transform>,
    ) {
        let t = time + self.offset;
        let cycle = t.rem_euclid(5.6);
        let open = match state {
            MonsterState::Stalking => opening(cycle),
            MonsterState::BeingRipped => 1.08,
            MonsterState::Knocked { .. } | MonsterState::Dying => 0.18,
        };
        for (i, &id) in self.blades.iter().enumerate() {
            let side = if i < BLADES { -1. } else { 1. };
            let index = u8::try_from(i % BLADES).expect("eleven blades per fan");
            let x = (f32::from(index) + 0.35) / 11.;
            let length = 1.08 * (0.5 + 0.5 * x) * if index % 4 == 2 { 0.84 } else { 1. };
            let width = 0.024 + 0.026 * length;
            let turn = 112. * (1. - x).powf(0.8);
            let sway = (TAU * (0.52 * t - 0.85 * x)).sin() * 3.5;
            let ring = cycle - 2.86;
            let flutter = if ring > 0. {
                5. * length * (-4.2 * ring).exp() * (TAU * 8.5 * ring - x * 5.).sin()
            } else {
                0.
            };
            let spread = (52. + turn * open + sway + flutter).to_radians();
            // The facets catch a travelling highlight as each blade rolls.
            let lap = (t / 1.1 - x * 0.60).rem_euclid(1.);
            let roll = 0.85 * (-((lap - 0.20) / 0.085).powi(2)).exp();
            if let Ok(mut pose) = parts.get_mut(id) {
                *pose =
                    Transform::from_xyz(side * (0.34 + 0.82 * x), 0.53 + 0.62 * x, 0.26 + 0.19 * x)
                        .with_rotation(
                            Quat::from_rotation_y(-side * 0.22)
                                * Quat::from_rotation_z(-side * spread)
                                * Quat::from_rotation_y(side * roll),
                        )
                        .with_scale(Vec3::new(width, length, width * 0.72));
            }
        }
    }
}
