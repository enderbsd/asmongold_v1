//! Unit tests for 1:1 scale NYC projection, ear-clipping, binary round-trip, and baked `nyc.city`.

use bevy_math::Vec3;
use city_data::{
    Building, CityChunk, CityMap, Vec2, build_chunk_meshes, mesh::triangulate_polygon,
    project_wgs84, simplify_ring,
};

const NYC_BYTES: &[u8] = include_bytes!("../../assets/nyc.city");

#[test]
fn wgs84_projection_matches_real_manhattan_landmark_distances() {
    let bryant = project_wgs84(-73.9832, 40.7536);
    assert!(bryant.length() < 0.01);

    // Empire State Building is ~615 m SSW of Bryant Park.
    let empire = project_wgs84(-73.9857, 40.7484);
    assert!(empire.y > 500. && empire.x < -150.);
    let d_esb = bryant.distance(empire);
    assert!((580.0..=650.0).contains(&d_esb), "ESB dist={d_esb}");

    // One World Trade Center is ~5.2 km SSW of Bryant Park.
    let wtc = project_wgs84(-74.0134, 40.7127);
    let d_wtc = bryant.distance(wtc);
    assert!((5000.0..=5400.0).contains(&d_wtc), "WTC dist={d_wtc}");
}

#[test]
fn ear_clipping_triangulates_concave_l_shaped_footprint_with_exact_area() {
    let l_shape = vec![
        Vec2::new(0., 0.),
        Vec2::new(0., 20.),
        Vec2::new(10., 20.),
        Vec2::new(10., 10.),
        Vec2::new(20., 10.),
        Vec2::new(20., 0.),
    ];
    let ring = simplify_ring(&l_shape, 0.1);
    let tris = triangulate_polygon(&ring);
    assert_eq!(tris.len(), ring.len() - 2);
    let area: f32 = tris
        .iter()
        .map(|&[a, b, c]| city_data::mesh::cross_up(ring[a], ring[b], ring[c]) * 0.5)
        .sum();
    assert!((area - 300.0).abs() < 0.5, "expected 300 m^2, got {area}");
}

#[test]
fn binary_encode_decode_round_trips_chunks_and_point_containment() {
    let ring = simplify_ring(
        &[
            Vec2::new(10., 10.),
            Vec2::new(10., 30.),
            Vec2::new(30., 30.),
            Vec2::new(30., 10.),
        ],
        0.1,
    );
    let map = CityMap {
        chunks: vec![CityChunk {
            cx: 0,
            cz: 0,
            buildings: vec![Building::new(125.4, 6, ring)],
        }],
        land_rings: vec![vec![
            Vec2::new(-100., -100.),
            Vec2::new(-100., 100.),
            Vec2::new(100., 100.),
            Vec2::new(100., -100.),
        ]],
        park_rings: Vec::new(),
    };
    let bytes = map.encode();
    let decoded = CityMap::decode(&bytes).expect("valid round-trip");
    assert_eq!(decoded.building_count(), 1);
    assert!((decoded.chunks[0].buildings[0].height_m - 125.4).abs() < 0.15);
    assert!(decoded.is_inside_building(Vec2::new(20., 20.), 0.));
    assert!(decoded.is_inside_building(Vec2::new(8.8, 20.), 1.5));
    assert!(!decoded.is_inside_building(Vec2::new(0., 0.), 1.5));

    let meshes = build_chunk_meshes(&decoded.chunks[0]);
    assert!(!meshes.walls.is_empty());
    assert!(!meshes.roofs.is_empty());
}

#[test]
fn baked_manhattan_contains_real_supertalls_and_open_bryant_park_spawn() {
    let map = CityMap::decode(NYC_BYTES).expect("valid assets/nyc.city");
    assert!(
        map.building_count() > 40_000,
        "expected full Manhattan (>40k buildings), got {}",
        map.building_count()
    );
    assert!(map.land_rings.len() > 10);
    assert!(map.park_rings.len() > 100);
    let max_h = map
        .chunks
        .iter()
        .flat_map(|c| c.buildings.iter())
        .map(|b| b.height_m)
        .fold(0.0_f32, f32::max);
    assert!(
        max_h > 440.0,
        "expected supertall skyline (>440 m), got {max_h}"
    );
    assert!(
        !map.is_inside_building(Vec2::ZERO, 2.0),
        "Bryant Park spawn origin should be clear of buildings"
    );
}

#[test]
fn rotated_towers_keep_their_outline_and_have_whole_window_bays() {
    let ring = simplify_ring(
        &[
            Vec2::new(-12., 6.),
            Vec2::new(8., 16.),
            Vec2::new(13., 6.),
            Vec2::new(-7., -4.),
        ],
        0.0,
    );
    let chunk = CityChunk {
        cx: 4,
        cz: -8,
        buildings: vec![
            Building::new(86.4, 6, ring.clone()),
            Building::new(
                12.0,
                1,
                ring.iter().map(|p| *p + Vec2::splat(50.)).collect(),
            ),
        ],
    };
    let distant = city_data::build_skyline_mesh(&chunk);
    assert!(!distant.is_empty());
    for [x, _, z] in distant.positions {
        assert!(
            ring.contains(&Vec2::new(x, z)),
            "skyline extends outside the tower"
        );
    }
    let detailed = build_chunk_meshes(&chunk);
    assert_eq!(
        detailed.wall_parameters.len(),
        detailed.walls.positions.len()
    );
    for quad in detailed.wall_parameters.as_chunks::<4>().0 {
        assert!(
            quad.iter()
                .all(|v| v.map(f32::to_bits) == quad[0].map(f32::to_bits))
        );
    }
    assert_ne!(detailed.wall_parameters[0], detailed.wall_parameters[4]);
    assert_eq!(
        detailed.wall_parameters,
        build_chunk_meshes(&chunk).wall_parameters
    );
    assert!(
        detailed
            .walls
            .uvs
            .iter()
            .flatten()
            .all(|v| v.fract().abs() < f32::EPSILON)
    );
    assert!((detailed.walls.uvs[2][1] - 24.).abs() < f32::EPSILON);
}

#[test]
fn close_detail_has_outward_faces_and_rooftop_equipment() {
    let chunk = CityChunk {
        cx: 0,
        cz: 0,
        buildings: vec![Building::new(
            24.,
            3,
            vec![
                Vec2::ZERO,
                Vec2::new(0., 25.),
                Vec2::new(30., 25.),
                Vec2::new(30., 0.),
            ],
        )],
    };
    let mesh = city_data::mesh::build_detail_mesh(&chunk);
    assert!(mesh.positions.iter().any(|p| p[1] > 25.));
    assert!(mesh.positions.iter().any(|p| p[0] < -2. && p[1] < 0.2));
    let (triangles, rest) = mesh.indices.as_chunks::<3>();
    assert!(!triangles.is_empty() && rest.is_empty());
    for tri in triangles {
        let [a, b, c] = tri.map(|i| Vec3::from_array(mesh.positions[i as usize]));
        let geometric_normal = (b - a).cross(c - a).normalize();
        for &i in tri {
            let normal = Vec3::from_array(mesh.normals[i as usize]);
            assert!(normal.dot(geometric_normal) > 0.999);
        }
    }
}

#[test]
fn bryant_park_survey_matches_42nd_street_and_preserves_setbacks() {
    let map = CityMap::decode(NYC_BYTES).expect("baked city");
    let mut by_bin = std::collections::BTreeMap::new();
    for building in map.chunks.iter().flat_map(|chunk| &chunk.buildings) {
        let Some(survey) = &building.survey else {
            continue;
        };
        assert!(by_bin.insert(survey.bin, building).is_none());
        let mut low = Vec3::splat(f32::INFINITY);
        let mut high = Vec3::splat(f32::NEG_INFINITY);
        let mut volume = 0.;
        let center = (building.min + building.max) * 0.5;
        let origin = Vec3::new(center.x, 0., center.y);
        for &[a, b, c] in &survey.faces {
            let normal = (b - a).cross(c - a);
            assert!(normal.is_finite() && normal.length_squared() > 1e-8);
            volume += (a - origin).dot(normal) / 6.;
            low = low.min(a).min(b).min(c);
            high = high.max(a).max(b).max(c);
        }
        assert!(volume > 0., "inward winding for {}", survey.bin);
        assert!(low.y.abs() < 0.001);
        assert!((high.y - building.height_m).abs() < 0.06);
        let mid = (low + high) * 0.5;
        assert!(Vec2::new(mid.x, mid.z).distance(center) < 0.08);
    }
    assert!(by_bin.len() >= 100);
    for (bin, style, floors, height, x, z) in [
        (1_034_195, 6, 15, 62.2, -21., -143.),
        (1_034_196, 7, 47, 195.5, 44., -122.),
        (1_034_197, 2, 17, 89.4, 87., -100.),
        (1_034_198, 2, 33, 114.8, 117., -80.),
        (1_034_199, 3, 58, 215.0, 169., -37.),
    ] {
        let b = by_bin[&bin];
        assert_eq!(b.style, style);
        assert_eq!(b.survey.as_ref().unwrap().floors, floors);
        assert!((b.height_m - height).abs() < 0.2);
        assert!(((b.min + b.max) * 0.5).distance(Vec2::new(x, z)) < 2.);
    }
    let tower = by_bin[&1_034_199];
    let chunk = CityChunk {
        cx: 0,
        cz: -1,
        buildings: vec![tower.clone()],
    };
    let sky = city_data::build_skyline_mesh(&chunk);
    let near = build_chunk_meshes(&chunk);
    assert_eq!(near.walls.positions.len(), near.wall_parameters.len());
    assert_eq!(near.roofs.positions.len(), near.roofs.styles.len());
    assert!(
        near.wall_parameters
            .iter()
            .all(|param| (param[0] - 19.).abs() < 0.01)
    );
    for (p, uv) in near.walls.positions.iter().zip(&near.walls.uvs) {
        assert!((uv[1] - p[1] * 58. / tower.height_m).abs() < 0.001);
    }
    let survey = tower.survey.as_ref().unwrap();
    assert_eq!(sky.indices.len(), survey.faces.len() * 3);
    assert_eq!(
        near.walls.indices.len() + near.roofs.indices.len(),
        sky.indices.len()
    );
    let mut roofs: Vec<_> = near.roofs.positions.iter().map(|p| p[1]).collect();
    roofs.sort_by(f32::total_cmp);
    roofs.dedup_by(|a, b| (*a - *b).abs() < 0.5);
    assert!(roofs.len() >= 12, "500 Fifth Avenue lost its stepped roof");
}

#[test]
fn survey_round_trip_preserves_triangle_coordinates_and_rejects_truncation() {
    let map = CityMap::decode(NYC_BYTES).unwrap();
    let b = map
        .chunks
        .iter()
        .flat_map(|chunk| &chunk.buildings)
        .find(|b| b.survey.is_some())
        .unwrap()
        .clone();
    let single = CityMap {
        chunks: vec![CityChunk {
            cx: 0,
            cz: 0,
            buildings: vec![b],
        }],
        ..CityMap::default()
    };
    let bytes = single.encode();
    let decoded = CityMap::decode(&bytes).unwrap();
    assert_eq!(decoded.encode(), bytes);
    assert!(matches!(
        CityMap::decode(&bytes[..bytes.len() / 2]),
        Err(city_data::FormatError::UnexpectedEof)
    ));
}
