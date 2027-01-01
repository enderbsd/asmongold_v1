//! Open-air sparring ring built entirely from shared primitives.
#[path = "fighter.rs"]
pub mod fighter;
use super::Sight;
use bevy::{camera::visibility::RenderLayers, core_pipeline::tonemapping::Tonemapping, prelude::*};
use bevy_rapier3d::prelude::Collider;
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
    mesa: Handle<Mesh>,
    stone: Handle<Mesh>,
    paints: HashMap<u32, Handle<StandardMaterial>>,
}

impl Kit {
    fn mesas(&self, c: &mut Commands) {
        for (x, z, width, height) in [
            (-22., -30., 7., 16.),
            (-14., -31., 3., 19.),
            (14., -37., 6., 19.),
            (21., -36., 3., 21.),
            (26., -18., 5., 11.),
            (-21., 17., 7., 13.),
        ] {
            for (h, w, layer, paint) in [
                (0.36, 1.32, 0.72, TERRACOTTA),
                (0.74, 0.94, 0.32, 0xc5_6c_48),
                (0.89, 0.97, 0.055, 0x75_39_37),
                (0.96, 1.01, 0.12, 0xe2_8b_57),
            ] {
                let pose = Transform::from_xyz(x, height * h, z)
                    .with_rotation(Quat::from_rotation_y(x * 0.44))
                    .with_scale(Vec3::new(width * w, height * layer, width * w * 0.86));
                c.spawn(self.part(&self.mesa, paint, pose));
            }
        }
    }

    fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        let mut paints = HashMap::new();
        for code in [
            INK, BLUE, OFFWHITE, ORANGE, STEEL, SAND, LIGHT, YELLOW, TERRACOTTA, 0xe2_8b_57,
            0xc5_6c_48, 0x75_39_37, 0x8e_49_39, 0x50_7b_68, 0xff_30_14,
        ] {
            let bright = [LIGHT, 0xff_30_14, YELLOW].contains(&code);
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
            mesa: meshes.add(
                Cylinder::new(1., 1.)
                    .mesh()
                    .resolution(7)
                    .build()
                    .with_duplicated_vertices()
                    .with_computed_flat_normals(),
            ),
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

    fn crate_stack(&self, c: &mut Commands, x: f32, z: f32, y: f32) {
        self.solid(c, [x, y + 0.72, z], [2.5, 1.44, 1.8], BLUE);
        for a in [-1., 1.] {
            self.block(c, [x + 1.14 * a, y + 0.72, z], [0.14, 1.49, 1.89], INK);
            self.block(c, [x, y + 0.72 + a * 0.62, z], [2.56, 0.1, 1.85], STEEL);
            self.block(c, [x + 0.82 * a, y + 0.72, z], [0.07, 1.47, 1.82], YELLOW);
        }
        for k in -3_i16..=3 {
            self.block(
                c,
                [x + f32::from(k) * 0.2, y + 0.72, z],
                [0.08, 1.16, 1.84],
                0x15_25_36,
            );
        }
    }

    fn landscape(&self, c: &mut Commands) {
        self.mesas(c);
        for k in 0_i16..52 {
            let i = f32::from(k);
            let a = i * 2.4;
            let r = 42. + (i * 32.).sin() * 10.;
            let high = 8. + (i * 8.1).cos() * 5.;
            let pos = Vec3::new(r * a.sin(), high * 0.28, r * a.cos());
            let paint =
                [0xc5_6c_48, 0xe2_8b_57, 0x8e_49_39, TERRACOTTA][usize::from(k.unsigned_abs()) % 4];
            let scale = Vec3::new(6. + 2. * a.sin(), high, 7.);
            let mut pose = Transform::from_translation(pos)
                .with_rotation(Quat::from_rotation_y(a))
                .with_scale(scale);
            c.spawn(self.part(&self.stone, paint, pose));
            pose.translation.y += high * 0.58;
            pose.scale *= Vec3::new(0.84, 0.52, 0.84);
            c.spawn(self.part(&self.stone, 0xe2_8b_57, pose));
        }
        for (x, z, h) in [
            (-10., -7., 2.8),
            (10., -12., 3.2),
            (-6., -17., 2.4),
            (7.2, -4., 1.7),
            (-9., 2., 1.9),
        ] {
            self.solid(c, [x, h / 2., z], [0.4, h, 0.4], 0x50_7b_68);
            for s in [-1., 1.] {
                let y = h * (0.51 + 0.12 * s);
                self.block(c, [x + s * 0.32, y, z], [0.58, 0.25, 0.25], 0x50_7b_68);
                self.block(
                    c,
                    [x + s * 0.6, y + 0.26, z],
                    [0.25, 0.77, 0.25],
                    0x50_7b_68,
                );
            }
        }
    }

    fn yard(&self, c: &mut Commands) {
        self.solid(c, [0., -0.3, -3.], [70., 0.6, 70.], SAND);
        for side in [-1., 1.] {
            self.solid(c, [12. * side, 1.7, -3.], [0.5, 3.4, 34.], 0xe2_8b_57);
            self.block(c, [12. * side, 3.46, -3.], [0.72, 0.12, 34.], OFFWHITE);
            for k in -3_i16..=3 {
                self.block(
                    c,
                    [11.72 * side, 1.85, f32::from(k) * 5. - 3.],
                    [0.25, 3.7, 0.46],
                    TERRACOTTA,
                );
            }
            self.solid(c, [0., 1.5, -3. + 17. * side], [24., 3., 0.5], TERRACOTTA);
            self.block(c, [0., 3.04, -3. + 17. * side], [24., 0.12, 0.65], OFFWHITE);
        }
        for x in [-8., 8.] {
            self.solid(c, [x, 3.2, -15.], [1.4, 6.4, 3.], OFFWHITE);
            self.block(c, [x, 4.7, -13.47], [1.42, 1.55, 0.08], ORANGE);
            self.block(c, [x, 6.43, -15.], [1.6, 0.14, 3.2], INK);
        }
        self.solid(c, [0., 5.9, -15.], [15., 0.56, 2.2], STEEL);
        for k in -10_i16..=10 {
            self.block(
                c,
                [f32::from(k) * 0.74, 6.27, -15.],
                [0.21, 0.24, 3.3],
                ORANGE,
            );
        }
        self.solid(c, [0., 2.7, -18.], [8., 5.4, 1.6], BLUE);
        for (x, y, w, h) in [
            (-1.6, 3.6, 0.24, 2.2),
            (-0.35, 3.6, 0.24, 2.2),
            (-0.98, 4.6, 1.4, 0.24),
            (-0.98, 2.6, 1.4, 0.24),
            (0.39, 4.05, 0.24, 1.35),
            (1.58, 3.6, 0.24, 2.2),
            (1.03, 3.42, 1.52, 0.24),
        ] {
            self.block(c, [x, y, -17.14], [w, h, 0.06], OFFWHITE);
        }
        for (x, z, y) in [
            (-6., -6., 0.),
            (-6., -6., 1.46),
            (5.6, -8., 0.),
            (8.8, 1., 0.),
            (-7., 5., 0.),
            (6., -16., 0.),
        ] {
            self.crate_stack(c, x, z, y);
        }
        self.ring(c);
    }

    fn ring(&self, c: &mut Commands) {
        let mat = 0x50_7b_68;
        self.block(c, [0., 0., 5.], [11.2, 0.012, 11.2], mat);
        self.block(c, [0., 0.009, 5.], [10.3, 0.009, 10.3], BLUE);
        for (radius, paint, y) in [
            (2.14, OFFWHITE, 0.016),
            (2.06, BLUE, 0.019),
            (0.81, OFFWHITE, 0.022),
            (0.72, ORANGE, 0.025),
        ] {
            c.spawn(self.part(
                &self.cylinder,
                paint,
                Transform::from_xyz(0., y, 5.).with_scale(Vec3::new(radius, 0.004, radius)),
            ));
        }
        for s in [-1., 1.] {
            for t in [-1., 1.] {
                let corner = [5.5 * s, 0.82, 5. + 5.5 * t];
                self.solid(c, corner, [0.41, 1.64, 0.41], INK);
                self.block(
                    c,
                    [corner[0], 1.21, corner[2]],
                    [0.48, 0.83, 0.48],
                    if t < 0. { ORANGE } else { OFFWHITE },
                );
            }
            for (x, z, w, d) in [(s * 5.5, 5., 0.07, 11.), (0., 5. + s * 5.5, 11., 0.07)] {
                c.spawn((
                    Transform::from_xyz(x, 0.68, z),
                    Collider::cuboid(w / 2., 0.68, d / 2.),
                ));
                for (h, paint) in [(0.28, INK), (0.64, OFFWHITE), (1., INK), (1.35, ORANGE)] {
                    self.block(c, [x, h, z], [w, 0.065, d], paint);
                }
            }
        }
    }
}
pub fn build(
    mut c: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut paints: ResMut<Assets<StandardMaterial>>,
) {
    let kit = Kit::new(&mut meshes, &mut paints);
    kit.landscape(&mut c);
    kit.yard(&mut c);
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
                start: 20.,
                end: 79.,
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
