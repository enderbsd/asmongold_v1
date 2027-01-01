//! Render the same surveyed silhouette for skyline, lit geometry and physics.
use super::{ChunkMesh, ChunkMeshes, style_color};
use crate::{Building, Survey, Vec3};

fn normal([a, b, c]: [Vec3; 3]) -> Vec3 {
    (b - a).cross(c - a).normalize()
}

pub(super) fn skyline(survey: &Survey, tint: [f32; 4], sky: &mut ChunkMesh) {
    for &face in &survey.faces {
        let n = normal(face);
        for p in face {
            let index = sky.push_vertex(p.to_array(), n.to_array(), [0.; 2], tint);
            sky.indices.push(index);
        }
    }
}

pub(super) fn bay_width(style: u8) -> f32 {
    match style {
        3 => 2.5,
        6 | 7 => 1.85,
        _ => 3.0,
    }
}

pub(super) fn append(building: &Building, survey: &Survey, out: &mut ChunkMeshes) {
    let [red, green, blue] = style_color(building.style, survey.bin as usize);
    let center = (building.min + building.max) * 0.5;
    let origin = Vec3::new(center.x, 0., center.y);
    let stream = u16::try_from(survey.bin & 0xffff).expect("masked to 16 bits");
    // UV1.x 16..23 selects a surveyed facade in city.slang.
    let params = [16. + f32::from(building.style), f32::from(stream)];
    let bay = bay_width(building.style);
    for &face in &survey.faces {
        let normal_vec = normal(face);
        let roof = normal_vec.y.abs() > 0.55;
        let dst = if roof {
            out.roofs.styles.extend([[8., 0.]; 3]);
            &mut out.roofs
        } else {
            out.wall_parameters.extend([params; 3]);
            &mut out.walls
        };
        // Project each plane from the building centre. Adjacent triangles
        // and stacked setbacks share a bay grid and a single lobby level.
        let tangent = Vec3::Y.cross(normal_vec).normalize_or_zero();
        for p in face {
            let u = 256. + (p - origin).dot(tangent) / bay;
            let fraction = p.y / building.height_m;
            let uv = [u, fraction * f32::from(survey.floors)];
            let light = if roof { 0.7 } else { 0.76 + 0.24 * fraction };
            let color = [red * light, green * light, blue * light, 1.];
            let index = dst.push_vertex(p.to_array(), normal_vec.to_array(), uv, color);
            dst.indices.push(index);
        }
    }
}
