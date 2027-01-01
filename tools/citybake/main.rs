//! Offline baker turning NYC OTI/DCP `GeoJSON` (buildings, shoreline, parks) into compact `nyc.city`.

#![forbid(unsafe_code)]

mod bryant;
mod tiles;

use city_data::{Building, CityChunk, CityMap, Vec2, chunk_coord, project_wgs84, simplify_ring};
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    env, fs,
    path::{Path, PathBuf},
    process::ExitCode,
};

const FEET_TO_METERS: f32 = 0.3048;

#[derive(Deserialize)]
struct FeatureCollection {
    features: Vec<Feature>,
}

#[derive(Deserialize)]
struct Feature {
    geometry: Option<GeoGeom>,
    #[serde(default)]
    properties: Option<Props>,
}

#[derive(Deserialize, Default)]
struct Props {
    #[serde(alias = "HEIGHT_ROOF", alias = "height_roof")]
    height_roof: Option<f64>,
    #[serde(alias = "CONSTRUCTION_YEAR", alias = "construction_year")]
    construction_year: Option<u16>,
    #[serde(alias = "BIN", alias = "bin")]
    bin: Option<u64>,
}

#[derive(Deserialize)]
#[serde(tag = "type", content = "coordinates")]
enum GeoGeom {
    Polygon(Vec<Vec<[f64; 2]>>),
    MultiPolygon(Vec<Vec<Vec<[f64; 2]>>>),
}

impl GeoGeom {
    fn outer_rings(&self) -> Vec<&[[f64; 2]]> {
        match self {
            Self::Polygon(rings) => rings.first().map_or_else(Vec::new, |r| vec![r.as_slice()]),
            Self::MultiPolygon(polys) => polys
                .iter()
                .filter_map(|p| p.first().map(Vec::as_slice))
                .collect(),
        }
    }
}

fn classify_style(height_m: f32, year: Option<u16>, bin_hash: usize) -> u8 {
    if height_m >= 180.0 {
        return if bin_hash.is_multiple_of(2) { 7 } else { 6 };
    }
    if height_m >= 95.0 {
        return match (year.unwrap_or(1975), bin_hash % 3) {
            (..=1945, _) => 3,
            (1946..=1975, 0) => 4,
            (1946..=1975, _) => 2,
            (_, 0) => 5,
            _ => 6,
        };
    }
    match year.unwrap_or(1930) {
        ..=1935 => match bin_hash % 3 {
            0 => 0,
            1 => 1,
            _ => 2,
        },
        1936..=1968 => match bin_hash % 3 {
            0 => 2,
            1 => 3,
            _ => 4,
        },
        _ => match bin_hash % 3 {
            0 => 4,
            1 => 5,
            _ => 6,
        },
    }
}

fn parse_buildings_dir(dir: &Path, pilot: &mut bryant::Pilot) -> Result<Vec<CityChunk>, String> {
    let mut files: Vec<PathBuf> = fs::read_dir(dir)
        .map_err(|e| format!("read_dir {}: {e}", dir.display()))?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|s| s.to_str()) == Some("geojson"))
        .collect();
    files.sort();
    if files.is_empty() {
        return Err(format!("no .geojson files found in {}", dir.display()));
    }

    let mut grid: BTreeMap<(i16, i16), Vec<Building>> = BTreeMap::new();
    let mut seen_idx: usize = 0;

    for path in files {
        let raw = fs::read_to_string(&path).map_err(|e| format!("read {}: {e}", path.display()))?;
        let fc: FeatureCollection =
            serde_json::from_str(&raw).map_err(|e| format!("parse {}: {e}", path.display()))?;
        for feature in fc.features {
            let Some(geom) = feature.geometry else {
                continue;
            };
            let props = feature.properties.unwrap_or_default();
            #[expect(
                clippy::cast_possible_truncation,
                reason = "building roof height in feet fits comfortably in f32"
            )]
            let height_ft = props.height_roof.unwrap_or(36.0) as f32;
            let height_m = (height_ft * FEET_TO_METERS).clamp(4.0, 600.0);
            let bin_hash = props
                .bin
                .and_then(|v| usize::try_from(v).ok())
                .unwrap_or(seen_idx);
            seen_idx += 1;
            let style = classify_style(height_m, props.construction_year, bin_hash);

            for outer in geom.outer_rings() {
                let projected: Vec<Vec2> = outer
                    .iter()
                    .map(|&[lon, lat]| project_wgs84(lon, lat))
                    .collect();
                let ring = simplify_ring(&projected, 0.40);
                if ring.len() < 3 {
                    continue;
                }
                let mut building = Building::new(height_m, style, ring);
                if let Some(bin) = props.bin.and_then(|v| u32::try_from(v).ok()) {
                    pilot.attach(bin, &mut building);
                }
                let center = (building.min + building.max) * 0.5;
                let key = chunk_coord(center);
                grid.entry(key).or_default().push(building);
            }
        }
    }

    Ok(grid
        .into_iter()
        .map(|((cx, cz), buildings)| CityChunk { cx, cz, buildings })
        .collect())
}

fn parse_areas(path: &Path, tolerance: f32) -> Result<Vec<Vec<Vec2>>, String> {
    let raw = fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let fc: FeatureCollection =
        serde_json::from_str(&raw).map_err(|e| format!("parse {}: {e}", path.display()))?;
    let mut rings = Vec::new();
    for feature in fc.features {
        let Some(geom) = feature.geometry else {
            continue;
        };
        for outer in geom.outer_rings() {
            let projected: Vec<Vec2> = outer
                .iter()
                .map(|&[lon, lat]| project_wgs84(lon, lat))
                .collect();
            let ring = simplify_ring(&projected, tolerance);
            if ring.len() >= 3 {
                rings.push(ring);
            }
        }
    }
    Ok(rings)
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() != 7 {
        return Err(
            "usage: citybake <buildings_dir> <borough.geojson> <parks.geojson> <profiles.json> <west.b3dm> <east.b3dm> <out.city>".into(),
        );
    }
    let buildings_dir = PathBuf::from(&args[0]);
    let borough_path = PathBuf::from(&args[1]);
    let parks_path = PathBuf::from(&args[2]);
    let mut pilot = bryant::Pilot::read(&args[3], &args[4..6])?;
    let out_path = PathBuf::from(&args[6]);

    let chunks = parse_buildings_dir(&buildings_dir, &mut pilot)?;
    pilot.report()?;
    let land_rings = parse_areas(&borough_path, 3.0)?;
    let park_rings = parse_areas(&parks_path, 1.8)?;
    let map = CityMap {
        chunks,
        land_rings,
        park_rings,
    };

    let encoded = map.encode();
    if let Some(parent) = out_path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|e| format!("mkdir {}: {e}", parent.display()))?;
    }
    fs::write(&out_path, &encoded).map_err(|e| format!("write {}: {e}", out_path.display()))?;

    let max_h = map
        .chunks
        .iter()
        .flat_map(|c| c.buildings.iter())
        .map(|b| b.height_m)
        .fold(0.0_f32, f32::max);
    let kib = encoded.len() / 1024;
    println!(
        "baked {} -> {} buildings across {} chunks, {} land rings, {} park rings, max height {:.1} m ({} KiB)",
        out_path.display(),
        map.building_count(),
        map.chunks.len(),
        map.land_rings.len(),
        map.park_rings.len(),
        max_h,
        kib,
    );
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("citybake: {msg}");
            ExitCode::FAILURE
        }
    }
}
