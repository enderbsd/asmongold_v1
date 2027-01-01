//! Ear-clipping triangulation, Douglas-Peucker simplification, and merged chunk mesh generation.

use crate::{Building, CityChunk, CityMap};
use bevy_math::Vec2;

const BAY_WIDTH_M: f32 = 12.8;
const FLOOR_HEIGHT_M: f32 = 14.4;

/// Eight architectural NYC facade base colors indexed by `Building::style`.
const PALETTE: [[f32; 3]; 8] = [
    [0.58, 0.37, 0.29], // 0: Pre-war brownstone
    [0.67, 0.44, 0.33], // 1: Warm terracotta brick
    [0.79, 0.75, 0.66], // 2: Classic limestone
    [0.85, 0.81, 0.71], // 3: Art Deco cream
    [0.63, 0.61, 0.58], // 4: Mid-century granite
    [0.52, 0.56, 0.61], // 5: Modern slate concrete
    [0.45, 0.61, 0.74], // 6: Blue-glass tower
    [0.66, 0.77, 0.85], // 7: Silver-ice supertall
];

#[derive(Clone, Debug, Default)]
pub struct ChunkMesh {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub colors: Vec<[f32; 4]>,
    pub indices: Vec<u32>,
}

impl ChunkMesh {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }

    fn push_vertex(
        &mut self,
        pos: [f32; 3],
        normal: [f32; 3],
        uv: [f32; 2],
        color: [f32; 4],
    ) -> u32 {
        let idx = u32::try_from(self.positions.len()).unwrap_or(u32::MAX);
        self.positions.push(pos);
        self.normals.push(normal);
        self.uvs.push(uv);
        self.colors.push(color);
        idx
    }

    fn push_quad(
        &mut self,
        p: [[f32; 3]; 4],
        normal: [f32; 3],
        uv: [[f32; 2]; 4],
        c_bot: [f32; 4],
        c_top: [f32; 4],
    ) {
        let v0 = self.push_vertex(p[0], normal, uv[0], c_bot);
        let v1 = self.push_vertex(p[1], normal, uv[1], c_bot);
        let v2 = self.push_vertex(p[2], normal, uv[2], c_top);
        let v3 = self.push_vertex(p[3], normal, uv[3], c_top);
        self.indices.extend_from_slice(&[v0, v1, v2, v0, v2, v3]);
    }
}

#[derive(Clone, Debug, Default)]
pub struct ChunkMeshes {
    pub walls: ChunkMesh,
    pub roofs: ChunkMesh,
}

/// Positive when 3D triangle `(a, b, c)` at constant Y has outward normal `+Y` (Bevy right-handed Y-up).
#[must_use]
pub fn cross_up(a: Vec2, b: Vec2, c: Vec2) -> f32 {
    (b.y - a.y) * (c.x - a.x) - (b.x - a.x) * (c.y - a.y)
}

/// Signed area with `+` matching upward-facing (`+Y`) polygon winding.
#[must_use]
pub fn signed_area_up(ring: &[Vec2]) -> f32 {
    let n = ring.len();
    if n < 3 {
        return 0.;
    }
    let mut area = 0.;
    for i in 0..n {
        let a = ring[i];
        let b = ring[(i + 1) % n];
        area += a.y * b.x - a.x * b.y;
    }
    area * 0.5
}

/// Remove consecutive near-duplicates, normalize to `+Y` winding, and run Douglas-Peucker simplification.
#[must_use]
pub fn simplify_ring(raw: &[Vec2], tolerance: f32) -> Vec<Vec2> {
    let mut clean: Vec<Vec2> = Vec::with_capacity(raw.len());
    for &p in raw {
        if clean
            .last()
            .is_none_or(|&prev| prev.distance_squared(p) > 0.01)
        {
            clean.push(p);
        }
    }
    if clean.len() > 2 && clean[0].distance_squared(*clean.last().unwrap_or(&Vec2::ZERO)) < 0.01 {
        clean.pop();
    }
    if clean.len() < 3 {
        return Vec::new();
    }
    let simplified = if clean.len() > 4 && tolerance > 0. {
        rdp_closed(&clean, tolerance)
    } else {
        clean
    };
    let mut out = simplified;
    if out.len() < 3 || signed_area_up(&out).abs() < 0.5 {
        return Vec::new();
    }
    if signed_area_up(&out) < 0. {
        out.reverse();
    }
    out
}

fn rdp_closed(ring: &[Vec2], tol: f32) -> Vec<Vec2> {
    let n = ring.len();
    let mut far_idx = 0;
    let mut max_d2 = -1.;
    for (i, &p) in ring.iter().enumerate().skip(1) {
        let d2 = ring[0].distance_squared(p);
        if d2 > max_d2 {
            max_d2 = d2;
            far_idx = i;
        }
    }
    if far_idx == 0 {
        return ring.to_vec();
    }
    let mut first_half = Vec::with_capacity(far_idx + 1);
    first_half.extend_from_slice(&ring[..=far_idx]);
    let mut second_half = Vec::with_capacity(n - far_idx + 1);
    second_half.extend_from_slice(&ring[far_idx..]);
    second_half.push(ring[0]);

    let mut a = rdp_open(&first_half, tol);
    let mut b = rdp_open(&second_half, tol);
    a.pop();
    b.pop();
    a.extend(b);
    if a.len() >= 3 { a } else { ring.to_vec() }
}

fn rdp_open(pts: &[Vec2], tol: f32) -> Vec<Vec2> {
    if pts.len() <= 2 {
        return pts.to_vec();
    }
    let first = pts[0];
    let last = pts[pts.len() - 1];
    let ab = last - first;
    let len_sq = ab.length_squared();
    let mut best_idx = 0;
    let mut best_d2 = -1.;
    for (i, &p) in pts.iter().enumerate().skip(1).take(pts.len() - 2) {
        let d2 = if len_sq < 1e-6 {
            p.distance_squared(first)
        } else {
            let t = ((p - first).dot(ab) / len_sq).clamp(0., 1.);
            p.distance_squared(first + ab * t)
        };
        if d2 > best_d2 {
            best_d2 = d2;
            best_idx = i;
        }
    }
    if best_d2 > tol * tol {
        let mut left = rdp_open(&pts[..=best_idx], tol);
        let right = rdp_open(&pts[best_idx..], tol);
        left.pop();
        left.extend(right);
        left
    } else {
        vec![first, last]
    }
}

/// Triangulate a simple polygon normalized to `+Y` winding using ear clipping.
/// Returns triangle vertex index triples into `ring`.
#[must_use]
pub fn triangulate_polygon(ring: &[Vec2]) -> Vec<[usize; 3]> {
    let len = ring.len();
    if len < 3 {
        return Vec::new();
    }
    let mut active: Vec<usize> = (0..len).collect();
    if signed_area_up(ring) < 0. {
        active.reverse();
    }
    let mut tris = Vec::with_capacity(len - 2);
    while active.len() > 3 {
        let rem = active.len();
        let mut clipped = None;
        for idx in 0..rem {
            let prev = active[(idx + rem - 1) % rem];
            let curr = active[idx];
            let next = active[(idx + 1) % rem];
            let (p0, p1, p2) = (ring[prev], ring[curr], ring[next]);
            if cross_up(p0, p1, p2) <= 1e-5 {
                continue;
            }
            let blocked = active.iter().any(|&other| {
                other != prev
                    && other != curr
                    && other != next
                    && point_in_tri_up(ring[other], p0, p1, p2)
            });
            if !blocked {
                clipped = Some((idx, [prev, curr, next]));
                break;
            }
        }
        if let Some((idx, tri)) = clipped {
            tris.push(tri);
            active.remove(idx);
        } else {
            // Degenerate/self-intersecting GIS ring fallback: clip best-area corner so we never hang.
            let mut best = 0;
            let mut best_area = f32::NEG_INFINITY;
            for idx in 0..rem {
                let p0 = ring[active[(idx + rem - 1) % rem]];
                let p1 = ring[active[idx]];
                let p2 = ring[active[(idx + 1) % rem]];
                let area = cross_up(p0, p1, p2);
                if area > best_area {
                    best_area = area;
                    best = idx;
                }
            }
            let prev = active[(best + rem - 1) % rem];
            let curr = active[best];
            let next = active[(best + 1) % rem];
            if best_area > 1e-6 {
                tris.push([prev, curr, next]);
            }
            active.remove(best);
        }
    }
    if active.len() == 3 && cross_up(ring[active[0]], ring[active[1]], ring[active[2]]) > 1e-6 {
        tris.push([active[0], active[1], active[2]]);
    }
    tris
}

fn point_in_tri_up(p: Vec2, a: Vec2, b: Vec2, c: Vec2) -> bool {
    let c1 = cross_up(a, b, p);
    let c2 = cross_up(b, c, p);
    let c3 = cross_up(c, a, p);
    c1 >= -1e-5 && c2 >= -1e-5 && c3 >= -1e-5
}

fn style_color(style: u8, seed: usize) -> [f32; 3] {
    let base = PALETTE[usize::from(style) % PALETTE.len()];
    let hash = u8::try_from((seed.wrapping_mul(2_654_435_761) >> 24) & 0xff).unwrap_or(0);
    let tint = 0.90 + 0.20 * (f32::from(hash) / 255.0);
    [
        (base[0] * tint).clamp(0., 1.),
        (base[1] * tint).clamp(0., 1.),
        (base[2] * tint).clamp(0., 1.),
    ]
}

fn append_building(building: &Building, seed: usize, out: &mut ChunkMeshes) {
    let ring = &building.ring;
    let n = ring.len();
    if n < 3 {
        return;
    }
    let h = building.height_m;
    let rgb = style_color(building.style, seed);
    let wall_bot = [rgb[0] * 0.72, rgb[1] * 0.72, rgb[2] * 0.72, 1.0];
    let wall_top = [rgb[0], rgb[1], rgb[2], 1.0];
    let roof_col = [
        (rgb[0] * 0.56 + 0.16).clamp(0., 1.),
        (rgb[1] * 0.56 + 0.16).clamp(0., 1.),
        (rgb[2] * 0.56 + 0.17).clamp(0., 1.),
        1.0,
    ];

    // Extrude outward-facing wall quads with real-world meter UVs.
    let v_top = (h / FLOOR_HEIGHT_M).max(0.5);
    for i in 0..n {
        let p0 = ring[i];
        let p1 = ring[(i + 1) % n];
        let edge = p1 - p0;
        let len = edge.length();
        if len < 0.05 {
            continue;
        }
        // Outward normal for +Y-wound polygon: d × (+Y) = (-dz, 0, dx) normalized.
        let nx = -edge.y / len;
        let nz = edge.x / len;
        let u_end = (len / BAY_WIDTH_M).max(0.5);
        out.walls.push_quad(
            [
                [p0.x, 0., p0.y],
                [p1.x, 0., p1.y],
                [p1.x, h, p1.y],
                [p0.x, h, p0.y],
            ],
            [nx, 0., nz],
            [[0., 0.], [u_end, 0.], [u_end, v_top], [0., v_top]],
            wall_bot,
            wall_top,
        );
    }

    // Triangulate flat roof slab.
    let base_idx = u32::try_from(out.roofs.positions.len()).unwrap_or(u32::MAX);
    for &p in ring {
        out.roofs
            .push_vertex([p.x, h, p.y], [0., 1., 0.], [0., 0.], roof_col);
    }
    for [a, b, c] in triangulate_polygon(ring) {
        let ia = base_idx + u32::try_from(a).unwrap_or(0);
        let ib = base_idx + u32::try_from(b).unwrap_or(0);
        let ic = base_idx + u32::try_from(c).unwrap_or(0);
        out.roofs.indices.extend_from_slice(&[ia, ib, ic]);
    }

    // Subtle mechanical penthouse crown on taller towers for authentic skyline silhouette.
    if h >= 48.0 {
        append_penthouse(building, roof_col, &mut out.roofs);
    }
}

fn append_penthouse(b: &Building, roof_col: [f32; 4], out: &mut ChunkMesh) {
    let size = b.max - b.min;
    let pw = (size.x * 0.34).clamp(4.0, 18.0);
    let pd = (size.y * 0.34).clamp(4.0, 18.0);
    if pw > size.x * 0.7 || pd > size.y * 0.7 {
        return;
    }
    let c = (b.min + b.max) * 0.5;
    if !b.contains_point(c, 0.) {
        return;
    }
    let ph = (b.height_m * 0.045).clamp(3.2, 9.5);
    let y0 = b.height_m;
    let y1 = y0 + ph;
    let x0 = c.x - pw * 0.5;
    let x1 = c.x + pw * 0.5;
    let z0 = c.y - pd * 0.5;
    let z1 = c.y + pd * 0.5;
    let side_col = [
        roof_col[0] * 0.85,
        roof_col[1] * 0.85,
        roof_col[2] * 0.85,
        1.0,
    ];
    let top_col = [
        (roof_col[0] * 1.08).min(1.),
        (roof_col[1] * 1.08).min(1.),
        (roof_col[2] * 1.08).min(1.),
        1.0,
    ];
    let uv = [[0., 0.], [1., 0.], [1., 1.], [0., 1.]];
    out.push_quad(
        [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]],
        [0., 0., 1.],
        uv,
        side_col,
        side_col,
    );
    out.push_quad(
        [[x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0]],
        [0., 0., -1.],
        uv,
        side_col,
        side_col,
    );
    out.push_quad(
        [[x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1]],
        [1., 0., 0.],
        uv,
        side_col,
        side_col,
    );
    out.push_quad(
        [[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]],
        [-1., 0., 0.],
        uv,
        side_col,
        side_col,
    );
    out.push_quad(
        [[x0, y1, z0], [x0, y1, z1], [x1, y1, z1], [x1, y1, z0]],
        [0., 1., 0.],
        uv,
        top_col,
        top_col,
    );
}

/// Build merged wall and roof meshes for all buildings in one 256 m chunk.
#[must_use]
pub fn build_chunk_meshes(chunk: &CityChunk) -> ChunkMeshes {
    let mut out = ChunkMeshes::default();
    for (idx, building) in chunk.buildings.iter().enumerate() {
        let seed = idx
            ^ (usize::from(chunk.cx.unsigned_abs()) << 12)
            ^ (usize::from(chunk.cz.unsigned_abs()) << 20);
        append_building(building, seed, &mut out);
    }
    out
}

/// Build a flat triangulated ground layer mesh (Manhattan landmass or parks).
#[must_use]
pub fn build_ground_mesh(rings: &[Vec<Vec2>], y: f32, color: [f32; 4]) -> ChunkMesh {
    let mut out = ChunkMesh::default();
    for ring in rings {
        if ring.len() < 3 {
            continue;
        }
        let base = u32::try_from(out.positions.len()).unwrap_or(u32::MAX);
        for &p in ring {
            out.push_vertex([p.x, y, p.y], [0., 1., 0.], [0., 0.], color);
        }
        for [a, b, c] in triangulate_polygon(ring) {
            let ia = base + u32::try_from(a).unwrap_or(0);
            let ib = base + u32::try_from(b).unwrap_or(0);
            let ic = base + u32::try_from(c).unwrap_or(0);
            out.indices.extend_from_slice(&[ia, ib, ic]);
        }
    }
    out
}

/// Build a single ultra-lightweight island-wide skyline mesh (AABB boxes for tall buildings >= 60 m)
/// so distant landmarks like One WTC and Empire State are always visible across the full 21 km island.
#[must_use]
pub fn build_skyline_mesh(map: &CityMap, min_height_m: f32) -> ChunkMesh {
    let mut out = ChunkMesh::default();
    let uv = [[0., 0.], [1., 0.], [1., 1.], [0., 1.]];
    for (ci, chunk) in map.chunks.iter().enumerate() {
        for (bi, b) in chunk.buildings.iter().enumerate() {
            if b.height_m < min_height_m {
                continue;
            }
            let rgb = style_color(b.style, ci * 1024 + bi);
            let c_bot = [rgb[0] * 0.72, rgb[1] * 0.72, rgb[2] * 0.72, 1.0];
            let c_top = [rgb[0], rgb[1], rgb[2], 1.0];
            let inset = 0.8;
            let (x0, x1) = (b.min.x + inset, b.max.x - inset);
            let (z0, z1) = (b.min.y + inset, b.max.y - inset);
            let h = b.height_m - inset;
            if x1 - x0 < 2.0 || z1 - z0 < 2.0 || h < 2.0 {
                continue;
            }
            out.push_quad(
                [[x0, 0., z1], [x1, 0., z1], [x1, h, z1], [x0, h, z1]],
                [0., 0., 1.],
                uv,
                c_bot,
                c_top,
            );
            out.push_quad(
                [[x1, 0., z0], [x0, 0., z0], [x0, h, z0], [x1, h, z0]],
                [0., 0., -1.],
                uv,
                c_bot,
                c_top,
            );
            out.push_quad(
                [[x1, 0., z1], [x1, 0., z0], [x1, h, z0], [x1, h, z1]],
                [1., 0., 0.],
                uv,
                c_bot,
                c_top,
            );
            out.push_quad(
                [[x0, 0., z0], [x0, 0., z1], [x0, h, z1], [x0, h, z0]],
                [-1., 0., 0.],
                uv,
                c_bot,
                c_top,
            );
            out.push_quad(
                [[x0, h, z0], [x0, h, z1], [x1, h, z1], [x1, h, z0]],
                [0., 1., 0.],
                uv,
                c_top,
                c_top,
            );
        }
    }
    out
}
