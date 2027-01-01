//! Shared procedural mesh and unlit/PBR material registry plus desert combat color palette.

use crate::enemy::kagune::CrystalMeshes;
use bevy::prelude::*;
use std::collections::HashMap;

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

#[must_use]
pub fn color(rgb: u32) -> Color {
    let [_, r, g, b] = rgb.to_be_bytes();
    Color::srgb_u8(r, g, b)
}

#[derive(Resource)]
pub struct Kit {
    pub crystals: CrystalMeshes,
    pub cube: Handle<Mesh>,
    pub cylinder: Handle<Mesh>,
    pub stone: Handle<Mesh>,
    paints: HashMap<u32, Handle<StandardMaterial>>,
}

impl Kit {
    pub fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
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
            crystals: CrystalMeshes::new(meshes, materials),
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
}
