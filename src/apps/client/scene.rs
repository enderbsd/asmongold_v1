//! Flat desert floor with distant rock silhouettes outside the playable area.
#[path = "fighter.rs"]
pub mod fighter;
use super::{Player, Session, Sight};
use bevy::{camera::visibility::RenderLayers, core_pipeline::tonemapping::Tonemapping, prelude::*};
use bevy_rapier3d::prelude::Collider;
use horde::{COUNT, EDGE, LAUNCH};
use std::collections::HashMap;

#[derive(Resource, Default)]
pub struct Framing {
    pub inside: bool,
}

#[derive(Component)]
pub struct Spark(pub Vec3);
#[derive(Component)]
pub struct Debris(Vec3, f32);

const INK: u32 = 0x15_25_36;
const BLUE: u32 = 0x21_60_75;
const OFFWHITE: u32 = 0xf8_eb_d5;
const ORANGE: u32 = 0xfe_56_25;
const STEEL: u32 = 0x0042_5364;
const SAND: u32 = 0xd4_a4_7a;
const LIGHT: u32 = 0x80_ff_ff;
const YELLOW: u32 = 0xff_bc_38;
const TERRACOTTA: u32 = 0xb4_53_36;

pub fn color(rgb: u32) -> Color {
    let [_, r, g, b] = rgb.to_be_bytes();
    Color::srgb_u8(r, g, b)
}

#[derive(Resource)]
pub struct Kit {
    cube: Handle<Mesh>,
    cylinder: Handle<Mesh>,
    stone: Handle<Mesh>,
    paints: HashMap<u32, Handle<StandardMaterial>>,
}

impl Kit {
    fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        let mut paints = HashMap::new();
        for code in [
            INK, BLUE, OFFWHITE, ORANGE, STEEL, SAND, LIGHT, YELLOW, TERRACOTTA, 0xe2_8b_57,
            0xc5_6c_48, 0x8e_49_39,
        ] {
            let bright = [LIGHT, YELLOW].contains(&code);
            paints.insert(
                code,
                materials.add(StandardMaterial {
                    base_color: color(code),
                    perceptual_roughness: 0.8,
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

    fn part(&self, mesh: &Handle<Mesh>, paint: u32, pose: Transform) -> impl Bundle + use<> {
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
        // The unit cube's transform scales its collider too.
        c.entity(id).insert(Collider::cuboid(0.5, 0.5, 0.5));
    }

    fn field(&self, c: &mut Commands) {
        self.solid(c, [0., -0.3, 0.], [230., 0.6, 230.], SAND);
        // A perimeter stripe marks the movement limit. The whole interior is clear.
        for s in [-EDGE, EDGE] {
            for (x, z, w, d) in [(s, 0., 0.32, 2. * EDGE), (0., s, 2. * EDGE, 0.32)] {
                self.block(c, [x, 0., z], [w, 0.012, d], OFFWHITE);
                c.spawn((
                    Transform::from_xyz(x, 1.5, z),
                    Collider::cuboid(w * 0.5, 1.5, d * 0.5),
                ));
            }
        }
        for k in 0..76_u16 {
            let a = f32::from(k) * 2.4;
            let radius = 80. / a.sin().abs().max(a.cos().abs());
            let height = 12. + 8. * (a * 7.23).sin();
            let pose = Transform::from_xyz(radius * a.cos(), height * 0.25, radius * a.sin())
                .with_rotation(Quat::from_rotation_y(a))
                .with_scale(Vec3::new(12., height, 10.));
            let paint = [TERRACOTTA, 0xc5_6c_48, 0xe2_8b_57, 0x8e_49_39][usize::from(k % 4)];
            c.spawn(self.part(&self.stone, paint, pose));
        }
    }
}

#[derive(Component)]
pub struct MonsterId {
    index: usize,
    scale: f32,
}

// Bake each palette into a single vertex-coloured mesh, shared by the entire crowd.
fn monster_mesh(skin: u32, crest: u32) -> Mesh {
    let piece = |paint, at: [f32; 3], size: [f32; 3], roll: f32| {
        let mut mesh = Mesh::from(Cuboid::default()).transformed_by(
            Transform::from_translation(at.into())
                .with_rotation(Quat::from_rotation_z(roll))
                .with_scale(size.into()),
        );
        mesh.insert_attribute(
            Mesh::ATTRIBUTE_COLOR,
            vec![color(paint).to_linear().to_f32_array(); mesh.count_vertices()],
        );
        mesh
    };
    let mut monster = piece(skin, [0., 0.54, 0.], [0.64, 0.64, 0.52], 0.);
    let mut add = |paint, at, size, roll| {
        monster
            .merge(&piece(paint, at, size, roll))
            .expect("identical cuboid attributes");
    };
    add(skin, [0., 0.99, -0.06], [0.79, 0.56, 0.61], 0.);
    add(crest, [0., 1.245, 0.], [0.57, 0.095, 0.46], 0.);
    add(INK, [0., 0.85, -0.371], [0.49, 0.138, 0.04], 0.);
    for s in [-1., 1.] {
        add(crest, [s * 0.435, 0.61, 0.], [0.218, 0.53, 0.31], s * 0.24);
        add(
            INK,
            [s * 0.47, 0.362, -0.04],
            [0.216, 0.157, 0.321],
            s * 0.18,
        );
        add(INK, [s * 0.20, 0.14, 0.], [0.21, 0.28, 0.35], 0.);
        add(
            OFFWHITE,
            [s * 0.326, 1.342, 0.],
            [0.125, 0.31, 0.13],
            -s * 0.38,
        );
        add(
            INK,
            [s * 0.186, 1.081, -0.374],
            [0.275, 0.164, 0.045],
            s * 0.24,
        );
        add(
            0xff_e5_49,
            [s * 0.173, 1.066, -0.403],
            [0.137, 0.078, 0.023],
            s * 0.24,
        );
        add(
            OFFWHITE,
            [s * 0.161, 0.884, -0.402],
            [0.069, 0.11, 0.032],
            -s * 0.1,
        );
    }
    monster
}

fn spawn_monsters(
    c: &mut Commands,
    meshes: &mut Assets<Mesh>,
    paints: &mut Assets<StandardMaterial>,
) {
    let variants = [
        (0x5b_b9_5e, 0x24_6b_56),
        (0xbd_69_d6, 0x62_38_88),
        (0xe2_57_3c, 0x9a_2a_42),
        (0x30_b8_ab, 0x1e_54_79),
    ]
    .map(|(skin, crest)| meshes.add(monster_mesh(skin, crest)));
    let paint = paints.add(StandardMaterial {
        perceptual_roughness: 0.86,
        ..default()
    });
    for i in 0..COUNT {
        c.spawn((
            MonsterId {
                index: usize::from(i),
                scale: 0.94 + 0.075 * f32::from(i).sin(),
            },
            Mesh3d(variants[usize::from(i) % variants.len()].clone()),
            MeshMaterial3d(paint.clone()),
        ));
    }
}

pub fn monsters(
    session: Res<Session>,
    player: Single<&Transform, With<Player>>,
    mut crowd: Query<(&MonsterId, &mut Transform, &mut Visibility), Without<Player>>,
) {
    let session = session.into_inner();
    let hero = player.into_inner().translation.with_y(0.);
    for (id, mut pose, mut visibility) in &mut crowd {
        let m = &session.horde.monsters[id.index];
        if m.down >= LAUNCH {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        }
        visibility.set_if_neq(Visibility::Inherited);
        let at = Vec3::new(m.position.x, 0., m.position.y);
        *pose = Transform::from_translation(at).looking_at(hero, Vec3::Y);
        if m.down > 0. {
            let t = m.down / LAUNCH;
            pose.translation += Vec3::new(
                m.launch.x * 3.6 * t,
                6.2 * t * (1. - t),
                m.launch.y * 3.6 * t,
            );
            pose.rotate_local_x(t * 5.);
            pose.scale = Vec3::splat(id.scale * (1. - t * t));
        } else {
            let bounce = m.phase.sin();
            pose.translation.y = 0.053 * bounce.abs();
            pose.rotate_local_z(0.052 * bounce);
            pose.scale = Vec3::splat(id.scale);
        }
    }
}
pub fn build(
    mut c: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut paints: ResMut<Assets<StandardMaterial>>,
) {
    let kit = Kit::new(&mut meshes, &mut paints);
    spawn_monsters(&mut c, &mut meshes, &mut paints);
    kit.field(&mut c);
    c.spawn((
        DirectionalLight {
            illuminance: 13_000.,
            shadow_maps_enabled: true,
            color: color(0xff_ec_d5),
            ..default()
        },
        Transform::from_xyz(-9., 12., 6.).looking_at(Vec3::ZERO, Vec3::Y),
        RenderLayers::from_layers(&[0, 1]),
    ));
    c.spawn((
        Sight::World,
        Camera3d::default(),
        Tonemapping::AcesFitted,
        Msaa::Off,
        Projection::Perspective(PerspectiveProjection {
            fov: 68_f32.to_radians(),
            ..default()
        }),
        DistanceFog {
            color: color(0xff_dd_bd),
            falloff: FogFalloff::Linear {
                start: 9.,
                end: 108.,
            },
            ..default()
        },
    ));
    let overlay = c
        .spawn((
            Sight::Hands,
            Camera3d::default(),
            Tonemapping::AcesFitted,
            Msaa::Off,
            Camera {
                order: 1,
                clear_color: ClearColorConfig::None,
                ..default()
            },
            Projection::Perspective(PerspectiveProjection {
                fov: 65_f32.to_radians(),
                near: 0.01,
                ..default()
            }),
            RenderLayers::layer(1),
        ))
        .id();
    fighter::spawn(&mut c, &kit, overlay);
    c.init_resource::<Framing>();
    c.insert_resource(kit);
}
pub fn particles(
    time: Res<Time>,
    kit: Res<Kit>,
    mut commands: Commands,
    sparks: Query<(Entity, &Spark)>,
    mut fragments: Query<(Entity, &mut Transform, &mut Debris)>,
) {
    let kit = kit.into_inner();
    for (id, t) in &sparks {
        commands.entity(id).despawn();
        for i in 0_u8..10 {
            let a = f32::from(i) * 2.4;
            let v = Vec3::new(a.cos() * 2.3, a.sin() * 2.2 + 1., a.cos().abs() * 2.);
            commands.spawn((
                kit.part(
                    &kit.cube,
                    if i % 2 == 0 { YELLOW } else { ORANGE },
                    Transform::from_translation(t.0).with_scale(Vec3::splat(0.052)),
                ),
                Debris(v, 0.33),
            ));
        }
    }
    let dt = time.into_inner().delta_secs();
    for (id, mut pose, mut debris) in &mut fragments {
        debris.0.y -= dt * 12.;
        debris.1 -= dt;
        pose.translation += debris.0 * dt;
        pose.rotate_x(dt * 12.);
        pose.scale = Vec3::splat(debris.1.max(0.) * 0.16);
        if debris.1 <= 0. {
            commands.entity(id).despawn();
        }
    }
}
