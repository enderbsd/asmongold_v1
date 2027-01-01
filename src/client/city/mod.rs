//! City map, chunk streaming and procedural materials.

pub(crate) mod material;
mod stream;

use bevy::{light::NotShadowCaster, prelude::*};
use city_data::{ChunkMesh, CityMap, build_ground_mesh, build_skyline_mesh};
use material::CityMaterial;
use menu::Screen;
use std::collections::HashMap;
use stream::{CityStreamer, spawn_initial_ring, stream_city_chunks, to_bevy_mesh};

const NYC_BYTES: &[u8] = include_bytes!(env!("CITY_MAP"));

#[derive(Resource)]
pub struct CityWorld {
    pub map: CityMap,
    pub chunk_index: HashMap<(i16, i16), usize>,
}

impl CityWorld {
    #[must_use]
    pub fn is_inside_building(&self, point: Vec2, margin: f32) -> bool {
        let (cx, cz) = city_data::chunk_coord(point);
        for dx in -1..=1_i16 {
            for dz in -1..=1_i16 {
                let Some(&idx) = self.chunk_index.get(&(cx + dx, cz + dz)) else {
                    continue;
                };
                if self.map.chunks[idx]
                    .buildings
                    .iter()
                    .any(|b| b.contains_point(point, margin))
                {
                    return true;
                }
            }
        }
        false
    }

    /// Returns true if any sampled point along the open segment `from..=to` clips a building.
    #[must_use]
    pub fn segment_hits_building(&self, from: Vec2, to: Vec2, margin: f32) -> bool {
        let steps = 10_u8;
        for i in 1..=steps {
            let t = f32::from(i) / f32::from(steps);
            if self.is_inside_building(from.lerp(to, t), margin) {
                return true;
            }
        }
        false
    }
}

#[derive(Resource)]
struct CityMaterials(Handle<CityMaterial>);

pub struct CityPlugin;

impl Plugin for CityPlugin {
    fn build(&self, app: &mut App) {
        let map = CityMap::decode(NYC_BYTES).expect("embedded assets/nyc.city must be valid");
        let chunk_index = map
            .chunks
            .iter()
            .enumerate()
            .map(|(i, c)| ((c.cx, c.cz), i))
            .collect();
        app.insert_resource(CityWorld { map, chunk_index })
            .init_resource::<Assets<CityMaterial>>()
            .init_resource::<CityStreamer>()
            .add_systems(Startup, setup_city)
            .add_systems(Update, stream_city_chunks.run_if(in_state(Screen::Playing)));
    }
}

fn setup_city(
    mut commands: Commands,
    city: Res<CityWorld>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut surfaces: ResMut<Assets<CityMaterial>>,
    mut streamer: ResMut<CityStreamer>,
) {
    let mats = CityMaterials(surfaces.add(CityMaterial::default()));
    for (rings, y, color, kind) in [
        (
            &city.map.land_rings,
            0.01,
            [0.088, 0.086, 0.082, 1.0],
            Surface::Asphalt,
        ),
        (
            &city.map.park_rings,
            0.03,
            [0.048, 0.098, 0.026, 1.0],
            Surface::Grass,
        ),
    ] {
        let ground = build_ground_mesh(rings, y, color);
        if !ground.is_empty() {
            commands.spawn((
                Mesh3d(meshes.add(surface_mesh(ground, kind))),
                MeshMaterial3d(mats.0.clone()),
            ));
        }
    }

    let distant = materials.add(StandardMaterial {
        base_color: Color::linear_rgb(0.62, 0.64, 0.68),
        perceptual_roughness: 0.34,
        metallic: 0.14,
        reflectance: 0.62,
        ..default()
    });
    for chunk in &city.map.chunks {
        let sky = build_skyline_mesh(chunk);
        if !sky.is_empty() {
            let entity = commands
                .spawn((
                    Mesh3d(meshes.add(to_bevy_mesh(sky))),
                    MeshMaterial3d(distant.clone()),
                    NotShadowCaster,
                ))
                .id();
            streamer.skyline.insert((chunk.cx, chunk.cz), entity);
        }
    }
    spawn_initial_ring(
        &mut commands,
        &mut meshes,
        &mats,
        &city,
        &mut streamer,
        Vec2::ZERO,
    );
    commands.insert_resource(mats);
}

// UV1.x uses 0..7 for extrusions, 16..23 for surveyed facades and 8..15 for surfaces.
enum Surface {
    Roof = 8,
    Asphalt = 9,
    Grass = 10,
    Trim = 12,
}

fn surface_mesh(src: ChunkMesh, surface: Surface) -> Mesh {
    let has_styles = !src.styles.is_empty();
    let count = src.positions.len();
    let mut mesh = to_bevy_mesh(src);
    if !has_styles {
        let params = vec![[f32::from(surface as u8), 0.]; count];
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, params);
    }
    mesh
}
