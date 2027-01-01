//! Flat desert arena with sandstone monoliths, shared procedural kit, interpolation, trails, and shockwaves.
#[path = "fighter.rs"]
pub mod fighter;

use crate::Sight;
use bevy::{core_pipeline::tonemapping::Tonemapping, prelude::*, time::Real};
use bevy_rapier3d::prelude::*;
use combat::EDGE;
use std::collections::HashMap;

pub const GROUP_WORLD: Group = Group::GROUP_1;
pub const GROUP_PLAYER: Group = Group::GROUP_2;
pub const GROUP_MONSTER: Group = Group::GROUP_3;
pub const GROUP_HELD_ARM: Group = Group::GROUP_4;
pub const GROUP_LOOSE_ARM: Group = Group::GROUP_5;
pub const GROUP_ARM_TARGET: Group = Group::GROUP_6;

pub const INK: u32 = 0x15_25_36;
pub const BLUE: u32 = 0x21_60_75;
pub const OFFWHITE: u32 = 0xf8_eb_d5;
pub const ORANGE: u32 = 0xfe_56_25;
pub const STEEL: u32 = 0x0042_5364;
pub const SAND: u32 = 0xd4_a4_7a;
pub const LIGHT: u32 = 0x80_ff_ff;
pub const YELLOW: u32 = 0xff_bc_38;
pub const TERRACOTTA: u32 = 0xb4_53_36;
pub const ICHOR: u32 = 0x52_ff_9c;
pub const EYE_GOLD: u32 = 0xff_e5_49;
pub const SOCKET_DARK: u32 = 0x1a_0b_1c;

pub const MONSTER_PALETTES: [(u32, u32); 4] = [
    (0x52_b5_62, 0x20_5f_4e),
    (0xb6_5f_d4, 0x5c_2f_82),
    (0xe0_52_38, 0x8f_24_3a),
    (0x2c_b3_a8, 0x18_4f_72),
];

#[derive(Resource, Default)]
pub struct Framing {
    pub inside: bool,
    pub aim_point: Vec3,
    pub aim_dir: Vec3,
    pub eye: Vec3,
    pub camera_rot: Quat,
}

#[derive(Component)]
pub struct Burst {
    pub at: Vec3,
    pub normal: Vec3,
    pub color: u32,
    pub count: u8,
    pub speed: f32,
}

#[derive(Component)]
pub struct Debris {
    vel: Vec3,
    life: f32,
    max_life: f32,
    size: f32,
}

#[derive(Component)]
pub struct TrailSegment {
    pub life: f32,
    pub max_life: f32,
    pub base_scale: Vec3,
}

#[derive(Component)]
pub struct ShockwaveRing {
    pub at: Vec3,
    pub max_radius: f32,
    pub color: u32,
}

#[derive(Component)]
pub struct ShockwaveShard {
    center: Vec3,
    dir: Vec3,
    max_radius: f32,
    life: f32,
    max_life: f32,
}

#[derive(Component, Clone, Copy)]
pub struct PrevPose {
    pub translation: Vec3,
    pub rotation: Quat,
}

impl PrevPose {
    #[must_use]
    pub const fn from_transform(t: Transform) -> Self {
        Self {
            translation: t.translation,
            rotation: t.rotation,
        }
    }
}

#[derive(Component)]
pub struct VisualRoot {
    pub owner: Entity,
}

#[must_use]
pub fn color(rgb: u32) -> Color {
    let [_, r, g, b] = rgb.to_be_bytes();
    Color::srgb_u8(r, g, b)
}

#[derive(Resource)]
pub struct Kit {
    pub cube: Handle<Mesh>,
    pub cylinder: Handle<Mesh>,
    pub stone: Handle<Mesh>,
    paints: HashMap<u32, Handle<StandardMaterial>>,
}

impl Kit {
    fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        let mut paints = HashMap::new();
        let mut codes = vec![
            INK,
            BLUE,
            OFFWHITE,
            ORANGE,
            STEEL,
            SAND,
            LIGHT,
            YELLOW,
            TERRACOTTA,
            ICHOR,
            EYE_GOLD,
            SOCKET_DARK,
            0xe2_8b_57,
            0xc5_6c_48,
            0x8e_49_39,
        ];
        for (skin, crest) in MONSTER_PALETTES {
            codes.push(skin);
            codes.push(crest);
        }
        for code in codes {
            let bright = [LIGHT, YELLOW, ICHOR, EYE_GOLD, ORANGE].contains(&code);
            paints.insert(
                code,
                materials.add(StandardMaterial {
                    base_color: color(code),
                    perceptual_roughness: if bright { 0.30 } else { 0.82 },
                    unlit: bright,
                    ..default()
                }),
            );
        }
        Self {
            cube: meshes.add(Cuboid::default()),
            cylinder: meshes.add(Cylinder::new(1., 1.)),
            stone: meshes.add(
                Sphere::new(1.)
                    .mesh()
                    .ico(1)
                    .expect("one subdivision")
                    .with_duplicated_vertices()
                    .with_computed_flat_normals(),
            ),
            paints,
        }
    }

    pub fn part(&self, mesh: &Handle<Mesh>, paint: u32, pose: Transform) -> impl Bundle + use<> {
        (
            Mesh3d(mesh.clone()),
            MeshMaterial3d(self.paints[&paint].clone()),
            pose,
        )
    }

    fn block(&self, c: &mut Commands, at: [f32; 3], size: [f32; 3], paint: u32) -> Entity {
        c.spawn(self.part(
            &self.cube,
            paint,
            Transform::from_translation(at.into()).with_scale(size.into()),
        ))
        .id()
    }

    fn solid(&self, c: &mut Commands, at: [f32; 3], size: [f32; 3], paint: u32) {
        let id = self.block(c, at, size, paint);
        c.entity(id).insert((
            RigidBody::Fixed,
            Collider::cuboid(0.5, 0.5, 0.5),
            CollisionGroups::new(GROUP_WORLD, Group::ALL),
            Friction::coefficient(0.9),
            Restitution::coefficient(0.2),
        ));
    }

    fn field(&self, commands: &mut Commands) {
        self.solid(commands, [0., -0.4, 0.], [210., 0.8, 210.], SAND);
        for side in [-EDGE, EDGE] {
            for (px, pz, width, depth) in [(side, 0., 0.36, 2. * EDGE), (0., side, 2. * EDGE, 0.36)]
            {
                self.block(commands, [px, 0.01, pz], [width, 0.02, depth], OFFWHITE);
                commands.spawn((
                    Transform::from_xyz(px, 3.0, pz),
                    RigidBody::Fixed,
                    Collider::cuboid(width * 0.5, 3.0, depth * 0.5),
                    CollisionGroups::new(GROUP_WORLD, Group::ALL),
                ));
            }
        }
        // Solid sandstone monoliths for dramatic physics ricochets.
        for idx in 0_u16..8 {
            let angle = f32::from(idx) * std::f32::consts::TAU / 8. + 0.35;
            let radius = EDGE - 11.5;
            let height = 4.8 + 1.8 * (angle * 3.1).sin();
            let px = radius * angle.cos();
            let pz = radius * angle.sin();
            let paint = [TERRACOTTA, 0xc5_6c_48][usize::from(idx % 2)];
            let id = commands
                .spawn((
                    self.part(
                        &self.cube,
                        paint,
                        Transform::from_xyz(px, height * 0.5, pz)
                            .with_rotation(Quat::from_rotation_y(angle))
                            .with_scale(Vec3::new(2.6, height, 2.2)),
                    ),
                    RigidBody::Fixed,
                    Collider::cuboid(0.5, 0.5, 0.5),
                    CollisionGroups::new(GROUP_WORLD, Group::ALL),
                    Restitution::coefficient(0.35),
                ))
                .id();
            commands.spawn((
                self.part(
                    &self.cube,
                    0x8e_49_39,
                    Transform::from_xyz(0., 0.52, 0.).with_scale(Vec3::new(1.08, 0.08, 1.08)),
                ),
                ChildOf(id),
            ));
        }
        for idx in 0_u16..64 {
            let angle = f32::from(idx) * 2.4;
            let radius = 58. / angle.sin().abs().max(angle.cos().abs());
            let height = 11. + 7. * (angle * 7.23).sin();
            let pose =
                Transform::from_xyz(radius * angle.cos(), height * 0.25, radius * angle.sin())
                    .with_rotation(Quat::from_rotation_y(angle))
                    .with_scale(Vec3::new(11., height, 9.5));
            let paint = [TERRACOTTA, 0xc5_6c_48, 0xe2_8b_57, 0x8e_49_39][usize::from(idx % 4)];
            commands.spawn(self.part(&self.stone, paint, pose));
        }
    }
}

pub fn build(
    mut c: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut paints: ResMut<Assets<StandardMaterial>>,
) {
    let kit = Kit::new(&mut meshes, &mut paints);
    kit.field(&mut c);
    crate::monster::spawn_all(&mut c, &kit);
    c.spawn((
        DirectionalLight {
            illuminance: 13_800.,
            shadow_maps_enabled: true,
            color: color(0xff_ec_d5),
            ..default()
        },
        Transform::from_xyz(-10., 16., 8.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    c.spawn((
        Sight::World,
        Camera3d::default(),
        Tonemapping::AcesFitted,
        Msaa::Off,
        Projection::Perspective(PerspectiveProjection {
            fov: 70_f32.to_radians(),
            near: 0.04,
            ..default()
        }),
        DistanceFog {
            color: color(0xff_dd_bd),
            falloff: FogFalloff::Linear {
                start: 16.,
                end: 94.,
            },
            ..default()
        },
    ));
    fighter::spawn(&mut c, &kit);
    c.init_resource::<Framing>();
    c.insert_resource(kit);
}

pub fn record_prev_poses(mut query: Query<(&Transform, &mut PrevPose)>) {
    for (transform, mut prev) in &mut query {
        prev.translation = transform.translation;
        prev.rotation = transform.rotation;
    }
}

pub fn interpolate_visuals(
    time: Res<Time<Fixed>>,
    bodies: Query<(&Transform, &PrevPose), Without<VisualRoot>>,
    mut visuals: Query<(&VisualRoot, &mut Transform)>,
) {
    let alpha = time.into_inner().overstep_fraction();
    for (root, mut local) in &mut visuals {
        let Ok((curr, prev)) = bodies.get(root.owner) else {
            continue;
        };
        let interp_pos = prev.translation.lerp(curr.translation, alpha);
        let interp_rot = prev.rotation.slerp(curr.rotation, alpha);
        let inv_rot = curr.rotation.conjugate();
        local.translation = inv_rot * (interp_pos - curr.translation);
        local.rotation = inv_rot * interp_rot;
    }
}

pub fn particles(
    time: Res<Time<Real>>,
    kit: Res<Kit>,
    mut commands: Commands,
    bursts: Query<(Entity, &Burst)>,
    mut fragments: Query<(Entity, &mut Transform, &mut Debris)>,
) {
    let kit = kit.into_inner();
    for (id, burst) in &bursts {
        commands.entity(id).despawn();
        let n = burst.normal.try_normalize().unwrap_or(Vec3::Y);
        let tangent = if n.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
        let u = n.cross(tangent).normalize();
        let v = n.cross(u).normalize();
        for i in 0..burst.count {
            let fi = f32::from(i);
            let azimuth = fi * 2.399_963_1;
            let spread = 0.25 + 0.72 * ((fi + 0.5) / f32::from(burst.count.max(1)));
            let dir = (n * (1. - spread * 0.45)
                + (u * azimuth.cos() + v * azimuth.sin()) * spread
                + Vec3::Y * 0.30)
                .normalize();
            let speed = burst.speed * (0.55 + 0.65 * (fi * 3.17).sin().abs());
            let max_life = 0.38 + 0.26 * (fi * 1.91).cos().abs();
            let size = 0.09 + 0.06 * (fi * 2.7).sin().abs();
            let paint = if i % 3 == 0 { YELLOW } else { burst.color };
            commands.spawn((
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

pub fn update_vfx(
    time: Res<Time<Real>>,
    kit: Res<Kit>,
    mut commands: Commands,
    rings: Query<(Entity, &ShockwaveRing)>,
    mut trails: Query<(Entity, &mut Transform, &mut TrailSegment), Without<ShockwaveShard>>,
    mut shards: Query<(Entity, &mut Transform, &mut ShockwaveShard), Without<TrailSegment>>,
) {
    let kit = kit.into_inner();
    for (id, ring) in &rings {
        commands.entity(id).despawn();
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
