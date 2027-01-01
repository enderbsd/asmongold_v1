//! 1:1 scale Full Manhattan plugin: embedded baked city data, procedural facades, and chunk streaming.

mod facade;
mod stream;

use bevy::prelude::*;
use city_data::{CityMap, build_ground_mesh, build_skyline_mesh};
use menu::Screen;
use std::collections::HashMap;
use stream::{CityStreamer, spawn_initial_ring, stream_city_chunks, to_bevy_mesh};

const NYC_BYTES: &[u8] = include_bytes!("../../../assets/nyc.city");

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
pub struct CityMaterials {
    pub walls: Handle<StandardMaterial>,
    pub roofs: Handle<StandardMaterial>,
}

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
    images: Option<ResMut<Assets<Image>>>,
    mut streamer: ResMut<CityStreamer>,
) {
    let facade_tex = images.map(|mut imgs| imgs.add(facade::build_facade_image()));
    let walls = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: facade_tex,
        perceptual_roughness: 0.42,
        metallic: 0.14,
        ..default()
    });
    let roofs = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.90,
        ..default()
    });
    let ground_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.94,
        ..default()
    });
    let skyline_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.55,
        ..default()
    });

    // Manhattan island asphalt landmass and green park polygons.
    let land_mesh = build_ground_mesh(&city.map.land_rings, 0.01, [0.22, 0.24, 0.27, 1.0]);
    if !land_mesh.is_empty() {
        commands.spawn((
            Mesh3d(meshes.add(to_bevy_mesh(&land_mesh))),
            MeshMaterial3d(ground_mat.clone()),
            Transform::IDENTITY,
        ));
    }
    let park_mesh = build_ground_mesh(&city.map.park_rings, 0.03, [0.25, 0.48, 0.24, 1.0]);
    if !park_mesh.is_empty() {
        commands.spawn((
            Mesh3d(meshes.add(to_bevy_mesh(&park_mesh))),
            MeshMaterial3d(ground_mat),
            Transform::IDENTITY,
        ));
    }

    // Island-wide distant skyline silhouette (inset 0.8 m to prevent Z-fighting with detailed chunks).
    let skyline = build_skyline_mesh(&city.map, 60.0);
    if !skyline.is_empty() {
        commands.spawn((
            Mesh3d(meshes.add(to_bevy_mesh(&skyline))),
            MeshMaterial3d(skyline_mat),
            Transform::IDENTITY,
        ));
    }

    let mats = CityMaterials { walls, roofs };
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
