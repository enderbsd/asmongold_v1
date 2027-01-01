//! Close-range trim. Only the 3×3 neighborhood builds this render-only mesh.
use super::{Building, ChunkMesh, CityChunk, Vec2};

type Paint = [f32; 4];
const PAVING: Paint = [0.29, 0.285, 0.265, 1.];
const STONE: Paint = [0.38, 0.36, 0.32, 1.];
const ZINC: Paint = [0.19, 0.21, 0.23, 1.];
const GRILLE: Paint = [0.048, 0.054, 0.065, 1.];

fn pos(p: Vec2, y: f32) -> [f32; 3] {
    [p.x, y, p.y]
}

// Extrude a section along the edge. Offset is positive outside. The bevel
// limit keeps spikes out of the street at acute corners in the map.
fn miter(a: Vec2, b: Vec2, c: Vec2) -> Vec2 {
    let n0 = (b - a).normalize_or_zero().perp();
    let n1 = (c - b).normalize_or_zero().perp();
    (n0 + n1) / (1.0 + n0.dot(n1)).max(0.5)
}

struct Edge {
    start: Vec2,
    end: Vec2,
    left: Vec2,
    right: Vec2,
    normal: Vec2,
}

impl Edge {
    fn strip(&self, mesh: &mut ChunkMesh, a: [f32; 2], b: [f32; 2], color: Paint) {
        let side = self.normal * (b[1] - a[1]).signum();
        let up = (a[0] - b[0]).signum();
        let normal = if (a[0] - b[0]).abs() < f32::EPSILON {
            [side.x, 0., side.y]
        } else {
            [0., up, 0.]
        };
        mesh.push_quad(
            [
                pos(self.start + self.left * a[0], a[1]),
                pos(self.end + self.right * a[0], a[1]),
                pos(self.end + self.right * b[0], b[1]),
                pos(self.start + self.left * b[0], b[1]),
            ],
            normal,
            [[0.; 2]; 4],
            color,
            color,
        );
    }
}

fn trim(mesh: &mut ChunkMesh, b: &Building) {
    let n = b.ring.len();
    let h = b.height_m;
    let rim = if b.style >= 6 { ZINC } else { STONE };
    for i in 0..n {
        let start = b.ring[i];
        let end = b.ring[(i + 1) % n];
        let length = start.distance(end);
        if length < 0.2 {
            continue;
        }
        let edge = Edge {
            start,
            end,
            left: miter(b.ring[(i + n - 1) % n], start, end),
            right: miter(start, end, b.ring[(i + 2) % n]),
            normal: (end - start).perp() / length,
        };
        // The cornice casts a shadow on the top floor. Its cap returns
        // into the roof, so a player flying over it sees a solid edge.
        edge.strip(mesh, [0.14, h - 0.24], [0.14, h + 0.48], rim);
        edge.strip(mesh, [0.14, h + 0.48], [-0.18, h + 0.48], rim);
        edge.strip(mesh, [-0.18, h + 0.48], [-0.18, h], ZINC);
        edge.strip(mesh, [0., h - 0.24], [0.14, h - 0.24], ZINC);

        if length > 3.5 {
            let y = h / (h / super::FLOOR_HEIGHT_M).round().max(1.);
            edge.strip(mesh, [0., y - 0.26], [0.48, y - 0.26], ZINC);
            edge.strip(mesh, [0.48, y - 0.26], [0.48, y], rim);
            edge.strip(mesh, [0.48, y], [0., y], ZINC);
        }
        // Keep paving below ankle height and clear of the open combat lawn.
        if h > 7. && length > 2. {
            edge.strip(mesh, [2.25, 0.11], [0., 0.11], PAVING);
            edge.strip(mesh, [2.25, 0.01], [2.25, 0.11], STONE);
        }
    }
}

fn plant(mesh: &mut ChunkMesh, b: &Building) {
    let size = b.max - b.min;
    if size.min_element() < 15. || b.height_m < 13. {
        return;
    }
    let c = (b.min + b.max) * 0.5;
    let y = b.height_m;
    // Keep the middle clear for the lift penthouse. Reject boxes straddling
    // the footprint on narrow, rotated or concave roofs.
    for side in [-1., 1.] {
        for dz in [-3.6, 0., 3.6] {
            let p = c + Vec2::new(side * (size.x * 0.31), dz);
            if ![-1.0, 1.0].into_iter().all(|x| {
                [-1.0, 1.0]
                    .into_iter()
                    .all(|z| b.contains_point(p + Vec2::new(x * 1.55, z * 1.25), 0.))
            }) {
                continue;
            }
            super::box_top(mesh, p, Vec2::new(2.9, 2.3), y, y + 1.3, ZINC, STONE);
            super::box_top(
                mesh,
                p,
                Vec2::splat(1.75),
                y + 1.3,
                y + 1.48,
                GRILLE,
                GRILLE,
            );
        }
    }
}

/// Architectural details are streamed separately from the collision shell.
#[must_use]
pub fn build_detail_mesh(chunk: &CityChunk) -> ChunkMesh {
    let mut mesh = ChunkMesh::default();
    for building in &chunk.buildings {
        if building.ring.len() >= 3 {
            trim(&mut mesh, building);
            plant(&mut mesh, building);
        }
    }
    mesh
}
