//! Close-range NYC architectural trim: cornices, belt courses, corner pilasters, storefront
//! awnings, sidewalks, HVAC chillers, and iconic cedar rooftop water towers.
use super::{Building, ChunkMesh, CityChunk, FLOOR_HEIGHT_M, Vec2};
use bevy_math::Vec3;

type Paint = [f32; 4];
type Style = [f32; 2];

const STYLE_STONE: Style = [12.0, 0.0];
const STYLE_METAL_ZINC: Style = [13.0, 0.32];
const STYLE_METAL_IRON: Style = [13.0, 0.26];
const STYLE_CEDAR: Style = [14.0, 0.0];
const STYLE_AWNING: Style = [15.0, 0.0];

const PAVING: Paint = [0.29, 0.285, 0.265, 1.];
const STONE: Paint = [0.40, 0.38, 0.34, 1.];
/// Galvanized zinc / brushed architectural steel linear F0 reflectance.
const ZINC: Paint = [0.58, 0.61, 0.65, 1.];
/// Dark structural steel / louvered vent grille linear F0 reflectance.
const GRILLE: Paint = [0.16, 0.17, 0.19, 1.];
/// Weathered cedar wood water-tower barrel staves.
const CEDAR: Paint = [0.29, 0.17, 0.10, 1.];
/// Wrought / painted dark steel trestle legs.
const IRON: Paint = [0.34, 0.36, 0.39, 1.];
const AWNING_GREEN: Paint = [0.065, 0.15, 0.09, 1.];
const AWNING_BURGUNDY: Paint = [0.20, 0.055, 0.06, 1.];
const AWNING_NAVY: Paint = [0.06, 0.09, 0.16, 1.];

fn pos(p: Vec2, y: f32) -> [f32; 3] {
    [p.x, y, p.y]
}

fn push_tri_flat(mesh: &mut ChunkMesh, a: Vec3, b: Vec3, c: Vec3, color: Paint, style: Style) {
    let n = (b - a).cross(c - a);
    if n.length_squared() < 1e-8 {
        return;
    }
    let normal = n.normalize().to_array();
    let v0 = mesh.push_vertex(a.to_array(), normal, [0., 0.], color);
    let v1 = mesh.push_vertex(b.to_array(), normal, [1., 0.], color);
    let v2 = mesh.push_vertex(c.to_array(), normal, [0.5, 1.], color);
    mesh.styles.extend_from_slice(&[style; 3]);
    mesh.indices.extend_from_slice(&[v0, v1, v2]);
}

fn push_quad_flat(mesh: &mut ChunkMesh, p: [Vec3; 4], color: Paint, style: Style) {
    let n = (p[1] - p[0]).cross(p[2] - p[0]);
    if n.length_squared() < 1e-8 {
        return;
    }
    let normal = n.normalize().to_array();
    mesh.push_quad(p.map(|v| v.to_array()), normal, [[0.; 2]; 4], color, color);
    mesh.styles.extend_from_slice(&[style; 4]);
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
}

impl Edge {
    fn strip(&self, mesh: &mut ChunkMesh, a: [f32; 2], b: [f32; 2], color: Paint, style: Style) {
        let p = [
            Vec3::from_array(pos(self.start + self.left * a[0], a[1])),
            Vec3::from_array(pos(self.end + self.right * a[0], a[1])),
            Vec3::from_array(pos(self.end + self.right * b[0], b[1])),
            Vec3::from_array(pos(self.start + self.left * b[0], b[1])),
        ];
        push_quad_flat(mesh, p, color, style);
    }
}

fn pilaster(
    mesh: &mut ChunkMesh,
    at: Vec2,
    dir: Vec2,
    out_n: Vec2,
    y: [f32; 2],
    (color, style): (Paint, Style),
) {
    let half_w = 0.24;
    let depth = 0.16;
    let p0 = at - dir * half_w;
    let p1 = at + dir * half_w;
    let f0 = p0 + out_n * depth;
    let f1 = p1 + out_n * depth;
    let [y0, y1] = y;
    // Front face (+out_n), left side (-dir), right side (+dir), top cap (+Y).
    push_quad_flat(
        mesh,
        [
            Vec3::new(f0.x, y0, f0.y),
            Vec3::new(f1.x, y0, f1.y),
            Vec3::new(f1.x, y1, f1.y),
            Vec3::new(f0.x, y1, f0.y),
        ],
        color,
        style,
    );
    push_quad_flat(
        mesh,
        [
            Vec3::new(p0.x, y0, p0.y),
            Vec3::new(f0.x, y0, f0.y),
            Vec3::new(f0.x, y1, f0.y),
            Vec3::new(p0.x, y1, p0.y),
        ],
        color,
        style,
    );
    push_quad_flat(
        mesh,
        [
            Vec3::new(f1.x, y0, f1.y),
            Vec3::new(p1.x, y0, p1.y),
            Vec3::new(p1.x, y1, p1.y),
            Vec3::new(f1.x, y1, f1.y),
        ],
        color,
        style,
    );
    push_quad_flat(
        mesh,
        [
            Vec3::new(p0.x, y1, p0.y),
            Vec3::new(p1.x, y1, p1.y),
            Vec3::new(f1.x, y1, f1.y),
            Vec3::new(f0.x, y1, f0.y),
        ],
        color,
        style,
    );
}

fn awning(mesh: &mut ChunkMesh, start: Vec2, end: Vec2, out_n: Vec2, color: Paint) {
    let dir = (end - start).normalize_or_zero();
    let len = start.distance(end);
    let inset = (len * 0.22).clamp(1.2, 4.0);
    let a = start + dir * inset;
    let b = end - dir * inset;
    if a.distance(b) < 2.2 {
        return;
    }
    let proj = 1.25;
    let y_hi = 3.55;
    let y_lo = 3.05;
    let y_valance = 2.82;
    let af = a + out_n * proj;
    let bf = b + out_n * proj;
    // Sloped top canopy + front drop valance + dark steel frame underside.
    push_quad_flat(
        mesh,
        [
            Vec3::new(af.x, y_lo, af.y),
            Vec3::new(bf.x, y_lo, bf.y),
            Vec3::new(b.x, y_hi, b.y),
            Vec3::new(a.x, y_hi, a.y),
        ],
        color,
        STYLE_AWNING,
    );
    push_quad_flat(
        mesh,
        [
            Vec3::new(af.x, y_valance, af.y),
            Vec3::new(bf.x, y_valance, bf.y),
            Vec3::new(bf.x, y_lo, bf.y),
            Vec3::new(af.x, y_lo, af.y),
        ],
        color,
        STYLE_AWNING,
    );
    push_quad_flat(
        mesh,
        [
            Vec3::new(a.x, y_hi, a.y),
            Vec3::new(b.x, y_hi, b.y),
            Vec3::new(bf.x, y_lo, bf.y),
            Vec3::new(af.x, y_lo, af.y),
        ],
        GRILLE,
        STYLE_METAL_IRON,
    );
}

fn trim_cornice_and_belts(
    mesh: &mut ChunkMesh,
    edge: &Edge,
    cornice_h: f32,
    floor_h: f32,
    length: f32,
    (rim, rim_style): (Paint, Style),
) {
    // Roof / podium cornice casting a crisp shadow on the top floor.
    edge.strip(
        mesh,
        [0.16, cornice_h - 0.26],
        [0.16, cornice_h + 0.50],
        rim,
        rim_style,
    );
    edge.strip(
        mesh,
        [0.16, cornice_h + 0.50],
        [-0.18, cornice_h + 0.50],
        rim,
        rim_style,
    );
    edge.strip(
        mesh,
        [-0.18, cornice_h + 0.50],
        [-0.18, cornice_h],
        ZINC,
        STYLE_METAL_ZINC,
    );
    edge.strip(
        mesh,
        [0., cornice_h - 0.26],
        [0.16, cornice_h - 0.26],
        ZINC,
        STYLE_METAL_ZINC,
    );

    if length > 3.5 {
        edge.strip(
            mesh,
            [0., floor_h - 0.28],
            [0.46, floor_h - 0.28],
            ZINC,
            STYLE_METAL_ZINC,
        );
        edge.strip(
            mesh,
            [0.46, floor_h - 0.28],
            [0.46, floor_h],
            rim,
            rim_style,
        );
        edge.strip(mesh, [0.46, floor_h], [0., floor_h], ZINC, STYLE_METAL_ZINC);
    }

    // Intermediate horizontal belt courses every 6 floors on taller buildings.
    if cornice_h >= 28.0 && length > 5.0 {
        let step = FLOOR_HEIGHT_M * 6.0;
        let mut y = step;
        while y < cornice_h - 5.0 {
            edge.strip(
                mesh,
                [0., y - 0.20],
                [0.22, y - 0.20],
                ZINC,
                STYLE_METAL_ZINC,
            );
            edge.strip(mesh, [0.22, y - 0.20], [0.22, y + 0.08], rim, rim_style);
            edge.strip(mesh, [0.22, y + 0.08], [0., y + 0.08], rim, rim_style);
            y += step;
        }
    }
}

fn trim(mesh: &mut ChunkMesh, b: &Building) {
    let n = b.ring.len();
    let h = b.height_m;
    let rim_pair = if b.style >= 6 {
        (ZINC, STYLE_METAL_ZINC)
    } else {
        (STONE, STYLE_STONE)
    };
    let size = b.max - b.min;
    let has_setback = h >= 100.0 && size.min_element() >= 18.0;
    let cornice_h = if has_setback {
        ((h * 0.44) / FLOOR_HEIGHT_M).round().max(4.0) * FLOOR_HEIGHT_M
    } else {
        h
    };
    let floor_h = h / (h / FLOOR_HEIGHT_M).round().max(1.);
    let awning_color = match b.style % 3 {
        0 => AWNING_GREEN,
        1 => AWNING_BURGUNDY,
        _ => AWNING_NAVY,
    };

    for i in 0..n {
        let start = b.ring[i];
        let end = b.ring[(i + 1) % n];
        let length = start.distance(end);
        if length < 0.2 {
            continue;
        }
        let dir = (end - start) / length;
        let out_n = (end - start).perp() / length;
        let edge = Edge {
            start,
            end,
            left: miter(b.ring[(i + n - 1) % n], start, end),
            right: miter(start, end, b.ring[(i + 2) % n]),
        };
        if h > 7. && length > 2. {
            edge.strip(mesh, [2.25, 0.11], [0., 0.11], PAVING, STYLE_STONE);
            edge.strip(mesh, [2.25, 0.01], [2.25, 0.11], STONE, STYLE_STONE);
        }
        // Extrusion-based belts and pilasters can float off a surveyed setback.
        if b.survey.is_some() {
            continue;
        }
        trim_cornice_and_belts(mesh, &edge, cornice_h, floor_h, length, rim_pair);
        if b.style <= 5 && length >= 7.5 && h >= 10.0 && (i + usize::from(b.style)) % 2 == 0 {
            awning(mesh, start, end, out_n, awning_color);
        }
        if cornice_h >= 14.0 && length >= 10.0 && cornice_h - 0.26 > floor_h + 3.0 {
            let y = [floor_h, cornice_h - 0.26];
            pilaster(mesh, start + dir * 0.65, dir, out_n, y, rim_pair);
            pilaster(mesh, end - dir * 0.65, dir, out_n, y, rim_pair);
            if length >= 22.0 {
                pilaster(mesh, start.lerp(end, 0.5), dir, out_n, y, rim_pair);
            }
        }
    }
}

// Anchor lobby details to the surveyed wall itself. Its ground edges follow
// the same direction as the shader's horizontal texture coordinate.
fn lobbies(mesh: &mut ChunkMesh, b: &Building, survey: &crate::Survey) {
    let bay = super::survey::bay_width(b.style);
    let center = (b.min + b.max) * 0.5;
    let height = b.height_m / f32::from(survey.floors);
    let finish = if b.style >= 6 {
        ZINC
    } else {
        [0.62, 0.39, 0.16, 1.]
    };
    for face in &survey.faces {
        let Some(i) = (0..3).find(|&i| face[i].y == 0. && face[(i + 1) % 3].y == 0.) else {
            continue;
        };
        let to_ground = |p: Vec3| Vec2::new(p.x, p.z);
        let start = to_ground(face[i]);
        let end = to_ground(face[(i + 1) % 3]);
        let length = start.distance(end);
        if length < 4.0 * bay || face[(i + 2) % 3].y < height {
            continue;
        }
        let dir = (end - start) / length;
        let outward = dir.perp();
        let edge = Edge {
            start,
            end,
            left: outward,
            right: outward,
        };
        edge.strip(mesh, [0.035, 0.10], [0.035, 0.42], GRILLE, STYLE_METAL_IRON);
        edge.strip(
            mesh,
            [0.08, height - 0.30],
            [0.08, height],
            GRILLE,
            STYLE_METAL_IRON,
        );
        edge.strip(
            mesh,
            [0.09, height - 0.08],
            [0.09, height],
            finish,
            STYLE_METAL_ZINC,
        );

        let mid = (start + end) * 0.5;
        let offset = (mid - center).dot(dir) / bay;
        let entry = mid + dir * ((offset.floor() + 0.5 - offset) * bay);
        let width = bay * 1.5;
        let canopy = Edge {
            start: entry - dir * width,
            end: entry + dir * width,
            left: outward,
            right: outward,
        };
        let top = (height - 0.12).min(3.8);
        let base = top - 0.32;
        canopy.strip(mesh, [0., base], [1.95, base], GRILLE, STYLE_METAL_IRON);
        canopy.strip(mesh, [1.95, base], [1.95, top], GRILLE, STYLE_METAL_IRON);
        canopy.strip(
            mesh,
            [1.96, base],
            [1.96, base + 0.065],
            finish,
            STYLE_METAL_ZINC,
        );
        canopy.strip(mesh, [1.95, top], [0., top], ZINC, STYLE_METAL_ZINC);
        for sign in [-1., 1.] {
            let jamb = entry + dir * sign * width;
            pilaster(
                mesh,
                jamb,
                dir,
                outward,
                [0.1, base],
                (finish, STYLE_METAL_ZINC),
            );
            let side = Edge {
                start: jamb + outward * (0.975 + sign * 0.975),
                end: jamb + outward * (0.975 - sign * 0.975),
                left: dir * sign,
                right: dir * sign,
            };
            side.strip(mesh, [0., base], [0., top], GRILLE, STYLE_METAL_IRON);
        }
    }
}

fn water_tower(mesh: &mut ChunkMesh, center: Vec2, roof_y: f32) {
    let leg_h = 2.5;
    let tank_h = 3.1;
    let cone_h = 1.25;
    let radius = 1.60;
    // 4 steel trestle legs supporting the cedar tank.
    for sx in [-0.95, 0.95] {
        for sz in [-0.95, 0.95] {
            super::box_top_styled(
                mesh,
                center + Vec2::new(sx, sz),
                Vec2::splat(0.22),
                [roof_y, roof_y + leg_h],
                [IRON, IRON],
                STYLE_METAL_IRON,
            );
        }
    }
    let y0 = roof_y + leg_h;
    let y1 = y0 + tank_h;
    let apex = Vec3::new(center.x, y1 + cone_h, center.y);
    let sides = 8_u16;
    for i in 0..sides {
        let a0 = f32::from(i) * std::f32::consts::TAU / f32::from(sides);
        let a1 = f32::from(i + 1) * std::f32::consts::TAU / f32::from(sides);
        // CW in (x, z) produces +Y-up outward normals via (p1 - p0) x (p2 - p0).
        let p0 = center + Vec2::new(a0.sin(), a0.cos()) * radius;
        let p1 = center + Vec2::new(a1.sin(), a1.cos()) * radius;
        push_quad_flat(
            mesh,
            [
                Vec3::new(p0.x, y0, p0.y),
                Vec3::new(p1.x, y0, p1.y),
                Vec3::new(p1.x, y1, p1.y),
                Vec3::new(p0.x, y1, p0.y),
            ],
            CEDAR,
            STYLE_CEDAR,
        );
        // Conical galvanized zinc roof cap.
        let r_cap = radius * 1.12;
        let c0 = center + Vec2::new(a0.sin(), a0.cos()) * r_cap;
        let c1 = center + Vec2::new(a1.sin(), a1.cos()) * r_cap;
        push_tri_flat(
            mesh,
            Vec3::new(c0.x, y1, c0.y),
            Vec3::new(c1.x, y1, c1.y),
            apex,
            ZINC,
            STYLE_METAL_ZINC,
        );
    }
}

fn plant(mesh: &mut ChunkMesh, b: &Building) {
    let size = b.max - b.min;
    if size.min_element() < 15. || b.height_m < 13. {
        return;
    }
    let c = (b.min + b.max) * 0.5;
    let y = b.height_m;
    // Iconic NYC wooden rooftop water tower on pre-war & mid-rise roofs.
    if b.style <= 4 && (16.0..=105.0).contains(&y) {
        let tower_pos = c + Vec2::new(size.x * 0.22, -size.y * 0.18);
        if b.contains_point(tower_pos, 0.)
            && [-1.0, 1.0].into_iter().all(|x| {
                [-1.0, 1.0]
                    .into_iter()
                    .all(|z| b.contains_point(tower_pos + Vec2::new(x * 2.0, z * 2.0), 0.))
            })
        {
            water_tower(mesh, tower_pos, y);
        }
    }

    // Rooftop HVAC chillers and louver units (kept clear of setbacks & narrow edges).
    if y >= 100.0 && size.min_element() >= 18.0 {
        return;
    }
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
            super::box_top_styled(
                mesh,
                p,
                Vec2::new(2.9, 2.3),
                [y, y + 1.3],
                [ZINC, ZINC],
                STYLE_METAL_ZINC,
            );
            super::box_top_styled(
                mesh,
                p,
                Vec2::splat(1.75),
                [y + 1.3, y + 1.48],
                [GRILLE, GRILLE],
                STYLE_METAL_IRON,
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
            if let Some(survey) = &building.survey {
                lobbies(&mut mesh, building, survey);
            } else {
                plant(&mut mesh, building);
            }
        }
    }
    mesh
}
