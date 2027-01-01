//! Progressive merged-mesh chunk streaming and 3x3 Rapier static trimesh collider ring.

use super::{CityMaterials, CityWorld};
use crate::{physics::GROUP_WORLD, player::Player};
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use bevy_rapier3d::prelude::*;
use city_data::{CHUNK_SIZE, ChunkMesh, build_chunk_meshes, chunk_center, chunk_coord};
use std::collections::{HashMap, HashSet};

const VISUAL_RADIUS_M: f32 = 2_800.0;
const VISUAL_UNLOAD_M: f32 = 3_300.0;
const PHYSICS_RING_CHUNKS: i16 = 1;
const CHUNKS_PER_FRAME: usize = 8;

#[derive(Resource, Default)]
pub struct CityStreamer {
    visuals: HashMap<(i16, i16), Vec<Entity>>,
    colliders: HashMap<(i16, i16), Entity>,
    cached_meshes: HashMap<(i16, i16), (Handle<Mesh>, Handle<Mesh>)>,
    last_player_chunk: Option<(i16, i16)>,
}

#[must_use]
pub fn to_bevy_mesh(src: &ChunkMesh) -> Mesh {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, src.positions.clone());
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, src.normals.clone());
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, src.uvs.clone());
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, src.colors.clone());
    mesh.insert_indices(Indices::U32(src.indices.clone()));
    mesh
}

fn build_collider(walls: &ChunkMesh, roofs: &ChunkMesh) -> Option<Collider> {
    let mut verts: Vec<Vec3> = Vec::with_capacity(walls.positions.len() + roofs.positions.len());
    let mut tris: Vec<[u32; 3]> =
        Vec::with_capacity((walls.indices.len() + roofs.indices.len()) / 3);

    for src in [walls, roofs] {
        let base = u32::try_from(verts.len()).unwrap_or(u32::MAX);
        verts.extend(src.positions.iter().map(|&p| Vec3::from_array(p)));
        for tri in src.indices.chunks_exact(3) {
            let (a, b, c) = (tri[0], tri[1], tri[2]);
            let (va, vb, vc) = (
                verts[(base + a) as usize],
                verts[(base + b) as usize],
                verts[(base + c) as usize],
            );
            if (vb - va).cross(vc - va).length_squared() > 1e-4 {
                tris.push([base + a, base + b, base + c]);
            }
        }
    }
    if tris.is_empty() {
        return None;
    }
    Collider::trimesh(verts, tris).ok()
}

fn spawn_chunk_visual(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &CityMaterials,
    city: &CityWorld,
    streamer: &mut CityStreamer,
    key: (i16, i16),
) {
    let Some(&idx) = city.chunk_index.get(&key) else {
        return;
    };
    let (walls_handle, roofs_handle) = if let Some(cached) = streamer.cached_meshes.get(&key) {
        cached.clone()
    } else {
        let built = build_chunk_meshes(&city.map.chunks[idx]);
        let pair = (
            meshes.add(to_bevy_mesh(&built.walls)),
            meshes.add(to_bevy_mesh(&built.roofs)),
        );
        streamer.cached_meshes.insert(key, pair.clone());
        pair
    };
    let w = commands
        .spawn((
            Mesh3d(walls_handle),
            MeshMaterial3d(mats.walls.clone()),
            Transform::IDENTITY,
        ))
        .id();
    let r = commands
        .spawn((
            Mesh3d(roofs_handle),
            MeshMaterial3d(mats.roofs.clone()),
            Transform::IDENTITY,
        ))
        .id();
    streamer.visuals.insert(key, vec![w, r]);
}

pub fn spawn_initial_ring(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &CityMaterials,
    city: &CityWorld,
    streamer: &mut CityStreamer,
    origin: Vec2,
) {
    let (pcx, pcz) = chunk_coord(origin);
    for dx in -2..=2_i16 {
        for dz in -2..=2_i16 {
            let key = (pcx + dx, pcz + dz);
            if city.chunk_index.contains_key(&key) {
                spawn_chunk_visual(commands, meshes, mats, city, streamer, key);
            }
        }
    }
    sync_physics_ring(commands, city, streamer, (pcx, pcz));
    streamer.last_player_chunk = Some((pcx, pcz));
}

fn sync_physics_ring(
    commands: &mut Commands,
    city: &CityWorld,
    streamer: &mut CityStreamer,
    center: (i16, i16),
) {
    let mut wanted = HashSet::new();
    for dx in -PHYSICS_RING_CHUNKS..=PHYSICS_RING_CHUNKS {
        for dz in -PHYSICS_RING_CHUNKS..=PHYSICS_RING_CHUNKS {
            let key = (center.0 + dx, center.1 + dz);
            if city.chunk_index.contains_key(&key) {
                wanted.insert(key);
            }
        }
    }
    streamer.colliders.retain(|key, entity| {
        if wanted.contains(key) {
            true
        } else {
            commands.entity(*entity).despawn();
            false
        }
    });
    for key in wanted {
        if streamer.colliders.contains_key(&key) {
            continue;
        }
        let Some(&idx) = city.chunk_index.get(&key) else {
            continue;
        };
        let built = build_chunk_meshes(&city.map.chunks[idx]);
        if let Some(collider) = build_collider(&built.walls, &built.roofs) {
            let entity = commands
                .spawn((
                    RigidBody::Fixed,
                    collider,
                    Transform::IDENTITY,
                    CollisionGroups::new(GROUP_WORLD, Group::ALL),
                    Friction::coefficient(0.85),
                    Restitution::coefficient(0.25),
                ))
                .id();
            streamer.colliders.insert(key, entity);
        }
    }
}

pub fn stream_city_chunks(
    mut commands: Commands,
    (city, mats): (Res<CityWorld>, Res<CityMaterials>),
    mut meshes: ResMut<Assets<Mesh>>,
    mut streamer: ResMut<CityStreamer>,
    player: Single<&Transform, With<Player>>,
) {
    let city = city.into_inner();
    let mats = mats.into_inner();
    let hero_xz = player.into_inner().translation.xz();
    let current_chunk = chunk_coord(hero_xz);

    if streamer.last_player_chunk != Some(current_chunk) {
        sync_physics_ring(&mut commands, city, &mut streamer, current_chunk);
        streamer.last_player_chunk = Some(current_chunk);
    }

    // Despawn far visual chunks cleanly to keep GPU memory & draw calls bounded.
    let unload_sq = VISUAL_UNLOAD_M * VISUAL_UNLOAD_M;
    streamer.visuals.retain(|&key, entities| {
        let dist_sq = chunk_center(key.0, key.1).distance_squared(hero_xz);
        if dist_sq <= unload_sq {
            true
        } else {
            for &e in entities.iter() {
                commands.entity(e).despawn();
            }
            false
        }
    });

    // Collect nearest unloaded chunks inside the visual horizon and upload up to CHUNKS_PER_FRAME.
    let load_sq = (VISUAL_RADIUS_M + CHUNK_SIZE).powi(2);
    let mut pending: Vec<(f32, (i16, i16))> = city
        .map
        .chunks
        .iter()
        .filter_map(|c| {
            let key = (c.cx, c.cz);
            if streamer.visuals.contains_key(&key) {
                return None;
            }
            let d2 = chunk_center(c.cx, c.cz).distance_squared(hero_xz);
            (d2 <= load_sq).then_some((d2, key))
        })
        .collect();
    pending.sort_by(|a, b| a.0.total_cmp(&b.0));

    for (_, key) in pending.into_iter().take(CHUNKS_PER_FRAME) {
        spawn_chunk_visual(&mut commands, &mut meshes, mats, city, &mut streamer, key);
    }
}
