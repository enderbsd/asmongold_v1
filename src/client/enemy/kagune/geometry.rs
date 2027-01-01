//! Flat-shaded, vertex-painted pieces. Meshes are built once, shared by every spawn.
use crate::kit::color;
use bevy::{asset::RenderAssetUsages, mesh::PrimitiveTopology, prelude::*};
use std::f32::consts::TAU;

const INK: u32 = 0x19_12_33;
const VIOLET: u32 = 0x63_45_c8;
const SILVER: u32 = 0xe6_dc_ff;
const GOLD: u32 = 0xff_bb_58;
const PLUM: u32 = 0x3a_23_67;

#[derive(Default)]
struct Facets {
    positions: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
}

fn tint(rgb: u32) -> Vec4 {
    Vec4::from_array(color(rgb).to_linear().to_f32_array())
}

impl Facets {
    fn triangle(&mut self, points: [Vec3; 3], colors: [Vec4; 3]) {
        let [a, b, c] = points;
        if (b - a).cross(c - a).length_squared() > 1e-14 {
            self.positions.extend(points.map(|p| p.to_array()));
            self.colors.extend(colors.map(|c| c.to_array()));
        }
    }

    fn band<const N: usize>(
        &mut self,
        low: [Vec3; N],
        high: [Vec3; N],
        base: u32,
        end: u32,
        tones: [f32; N],
    ) {
        for (i, tone) in tones.into_iter().enumerate() {
            let j = (i + 1) % N;
            let shade = Vec4::new(tone, tone, tone, 1.);
            let bottom = tint(base) * shade;
            let top = tint(end) * shade;
            self.triangle([low[i], low[j], high[j]], [bottom, bottom, top]);
            self.triangle([low[i], high[j], high[i]], [bottom, top, top]);
        }
    }

    // Horizontal sections in ascending order: height, half width, half depth, colour.
    fn shell(&mut self, center: Vec3, rows: &[(f32, f32, f32, u32)]) {
        let ring = |(y, rx, rz, _): (f32, f32, f32, u32)| {
            std::array::from_fn::<_, 12, _>(|i| {
                let angle = TAU * f32::from(u8::try_from(i).expect("twelve facets")) / 12.;
                center + Vec3::new(rx * angle.cos(), y, -rz * angle.sin())
            })
        };
        for &[low, high] in rows.array_windows() {
            self.band(ring(low), ring(high), low.3, high.3, [1.; 12]);
        }
    }

    /// Diamond-section taper, also used for the crest, locks of hair and the wing spars.
    fn spike(&mut self, start: Vec3, end: Vec3, width: f32, base: u32, tip: u32) {
        let axis = (end - start).normalize();
        let side = axis.cross(Vec3::Z).normalize_or_zero() * width;
        let depth = axis.cross(side) * 0.65;
        let middle = start.lerp(end, 0.32);
        let ridge = [side, depth, -side, -depth].map(|v| middle + v);
        self.band([start; 4], ridge, base, base, [1.; 4]);
        self.band(ridge, [end; 4], base, tip, [1.; 4]);
    }

    fn finish(self) -> Mesh {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, self.colors);
        mesh.compute_flat_normals();
        mesh
    }
}

// The off-centre hexagon, narrowing shaft and slanted point from
// claire-kagune/laws/crystals.js. +Y follows the blade, -Z faces the player.
pub(super) fn blade(forked: bool) -> Mesh {
    let mut mesh = Facets::default();
    let six = [
        (1., 0.),
        (0.30, 0.46),
        (-0.46, 0.27),
        (-1., 0.),
        (-0.46, -0.27),
        (0.30, -0.46),
    ];
    let section = |y: f32, width: f32, depth: f32, shift: f32, slant: f32| {
        six.map(|(x, z)| Vec3::new(x * width + shift, y + x * slant, -z * depth))
    };
    let base = section(0., 0.80, 1., 0., 0.);
    let mid = section(0.40, 0.93, 0.93, 0., 0.);
    let shoulder = section(0.82, 0.84, 0.84, 0., 0.);
    let bevel = section(0.892, 0.55, 0.67, 0.12, 0.022);
    let tones = [0.74, 1.28, 0.52, 0.54, 1.18, 0.66];
    mesh.band([Vec3::ZERO; 6], base, INK, INK, tones);
    mesh.band(base, mid, 0x1a_11_40, VIOLET, tones);
    mesh.band(mid, shoulder, VIOLET, 0xad_8c_ff, tones);
    mesh.band(shoulder, bevel, 0xb9_9a_ff, SILVER, tones);
    mesh.band(
        bevel,
        [Vec3::new(0.35, 1., 0.); 6],
        SILVER,
        0xf1_e4_ff,
        tones,
    );
    // Thin bright front ridges, a second row of small crystals, and forked tips.
    for side in [-1., 1.] {
        let offset = Vec3::new(side * 0.44, 0., 0.52);
        mesh.spike(
            offset,
            offset + Vec3::new(side * 0.55, 0.38, 0.12),
            0.17,
            VIOLET,
            SILVER,
        );
    }
    if forked {
        for (side, height) in [(-1., 0.35), (1., 0.54)] {
            let start = Vec3::new(0., height, 0.);
            mesh.spike(
                start,
                start + Vec3::new(side * 2.05, 0.37, 0.15),
                0.43,
                VIOLET,
                0xf1_e4_ff,
            );
        }
    }
    mesh.finish()
}

pub(super) fn body() -> Mesh {
    let mut mesh = Facets::default();
    // The armoured waist flares into a double-layered skirt.
    mesh.shell(
        Vec3::ZERO,
        &[
            (-0.58, 0., 0., INK),
            (-0.58, 0.60, 0.43, PLUM),
            (-0.54, 0.61, 0.44, GOLD),
            (-0.51, 0.61, 0.44, SILVER),
            (-0.14, 0.35, 0.28, VIOLET),
            (-0.11, 0.36, 0.30, GOLD),
            (-0.05, 0.33, 0.29, INK),
            (0.30, 0.47, 0.44, PLUM),
            (0.51, 0.55, 0.37, INK),
            (0.61, 0.44, 0.31, VIOLET),
            (0.67, 0.23, 0.21, GOLD),
            (0.80, 0.19, 0.17, INK),
            (0.80, 0., 0., INK),
        ],
    );
    for i in 0..16_u8 {
        let angle = TAU * f32::from(i) / 16.;
        let radial = Vec3::new(angle.cos(), 0., 0.75 * angle.sin());
        mesh.spike(
            radial * 0.31,
            radial * 0.68 - Vec3::Y * 0.59,
            0.12,
            PLUM,
            SILVER,
        );
    }
    // Dark full-face mask beneath a pale, faceted crown.
    mesh.shell(
        Vec3::new(0., 0., -0.11),
        &[
            (0.69, 0., 0., INK),
            (0.79, 0.23, 0.26, PLUM),
            (1.04, 0.34, 0.33, INK),
            (1.22, 0.33, 0.32, INK),
            (1.24, 0.37, 0.36, GOLD),
            (1.37, 0.29, 0.27, SILVER),
            (1.47, 0., 0., SILVER),
        ],
    );
    mesh.spike(
        Vec3::new(0., 1.44, -0.25),
        Vec3::new(0., 0.96, -0.50),
        0.126,
        SILVER,
        GOLD,
    );
    for side in [-1., 1.] {
        mantle(&mut mesh, side);
    }
    mesh.finish()
}

fn mantle(mesh: &mut Facets, side: f32) {
    let p = |x, y, z| Vec3::new(side * x, y, z);
    mesh.spike(p(0.19, 1.24, 0.), p(0.53, 1.77, 0.14), 0.115, GOLD, SILVER);
    mesh.spike(
        p(0.10, 1.43, -0.26),
        p(0.34, 0.94, -0.33),
        0.13,
        SILVER,
        0xb4_a0_e9,
    );
    for i in 0..6_u8 {
        let a = f32::from(i) * 0.32;
        let length = if i.is_multiple_of(2) { 0.56 } else { 0.77 };
        mesh.spike(
            p(0.19 * a.cos(), 1.40, 0.18 * a.sin() - 0.15),
            p(0.48 * a.cos(), length, 0.58 * a.sin() - 0.12),
            0.17,
            SILVER,
            0x92_71_cc,
        );
    }
    // Shoulder armour, folded arms, gauntlets, and a rib along the top of the fan.
    mesh.spike(p(0.30, 0.57, 0.02), p(0.83, 0.64, 0.02), 0.24, VIOLET, GOLD);
    mesh.spike(p(0.45, 0.71, 0.), p(0.69, -0.03, -0.04), 0.18, PLUM, SILVER);
    mesh.spike(
        p(0.60, 0.22, -0.02),
        p(0.78, -0.42, -0.35),
        0.17,
        SILVER,
        PLUM,
    );
    mesh.spike(
        p(0.70, -0.18, -0.20),
        p(0.78, -0.54, -0.36),
        0.12,
        INK,
        GOLD,
    );
    mesh.spike(
        p(0.15, 0.34, 0.21),
        p(1.22, 1.20, 0.48),
        0.12,
        VIOLET,
        SILVER,
    );
}

pub(super) fn leg() -> Mesh {
    let mut mesh = Facets::default();
    mesh.shell(
        Vec3::ZERO,
        &[
            (-0.78, 0., 0., INK),
            (-0.78, 0.135, 0.18, INK),
            (-0.65, 0.12, 0.13, PLUM),
            (-0.39, 0.16, 0.15, PLUM),
            (-0.36, 0.17, 0.16, GOLD),
            (-0.33, 0.16, 0.16, INK),
            (-0.12, 0.16, 0.16, INK),
            (0.08, 0.15, 0.15, PLUM),
            (0.08, 0., 0., INK),
        ],
    );
    mesh.shell(
        Vec3::new(0., 0., -0.10),
        &[
            (-0.79, 0., 0., INK),
            (-0.79, 0.15, 0.245, INK),
            (-0.745, 0.15, 0.245, GOLD),
            (-0.71, 0.15, 0.245, PLUM),
            (-0.59, 0., 0., INK),
        ],
    );
    mesh.finish()
}

/// Model the same 74 cm upper arm and bent forearm used by the finisher.
/// Build along +Y, then turn the whole piece down the socket's -Z axis.
pub(super) fn claw() -> Mesh {
    let mut mesh = Facets::default();
    mesh.shell(
        Vec3::ZERO,
        &[
            (-0.06, 0., 0., INK),
            (0., 0.175, 0.175, PLUM),
            (0.14, 0.17, 0.17, VIOLET),
            (0.17, 0.18, 0.18, GOLD),
            (0.20, 0.18, 0.18, PLUM),
            (0.62, 0.11, 0.11, INK),
            (0.72, 0.19, 0.19, GOLD),
            (0.78, 0.18, 0.18, PLUM),
            (0.86, 0., 0., INK),
        ],
    );
    let elbow = mesh.positions.len();
    mesh.shell(
        Vec3::ZERO,
        &[
            (0., 0.13, 0.13, INK),
            (0.18, 0.19, 0.17, VIOLET),
            (0.55, 0.13, 0.12, PLUM),
            (0.58, 0.15, 0.14, GOLD),
            (0.64, 0.14, 0.13, GOLD),
            (0.69, 0.19, 0.16, INK),
            (0.82, 0.17, 0.15, PLUM),
            (0.87, 0., 0., VIOLET),
        ],
    );
    for i in 0..3_u8 {
        let angle = TAU * f32::from(i) / 3.;
        let radial = Vec3::new(angle.sin(), 0., angle.cos());
        let at = |r, y| radial * r + Vec3::Y * y;
        mesh.spike(at(0.12, 0.51), at(0.26, -0.03), 0.105, VIOLET, SILVER);
        mesh.spike(at(0.12, 0.69), at(0.26, 1.05), 0.087, GOLD, SILVER);
        mesh.spike(at(0.225, 0.94), at(0.09, 1.24), 0.068, SILVER, 0xaa_77_ff);
    }
    for point in &mut mesh.positions[elbow..] {
        let p = Quat::from_rotation_x(0.32) * Vec3::from_array(*point);
        *point = (p + Vec3::new(0., 0.74, -0.06)).to_array();
    }
    mesh.finish()
}
