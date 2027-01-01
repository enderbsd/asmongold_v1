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
