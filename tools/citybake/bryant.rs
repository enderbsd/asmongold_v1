//! Reconcile 2014 shells with current footprints by building identifier (BIN).
use crate::tiles::{self, Shells};
use city_data::{Building, Survey, Vec2, Vec3};
use serde::Deserialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
};

const FRONTAGE: std::ops::RangeInclusive<u32> = 1_034_195..=1_034_199;

#[derive(Deserialize)]
struct Profile {
    numbldgs: Option<u32>,
    numfloors: Option<f32>,
    wall: Option<String>,
    landmark: Option<String>,
    design: Option<String>,
}

impl Profile {
    // DOB filings list multiple materials without surface areas. Prefer LPC's
    // primary material and design, then classify the listed wall assembly.
    fn style(&self) -> Option<u8> {
        let material = self.landmark.as_deref().unwrap_or_default();
        let wall = self.wall.as_deref().unwrap_or_default();
        if self.design.as_deref() == Some("Art Deco") && material.contains("Limestone") {
            Some(3)
        } else if material.contains("Brick") {
            Some(1)
        } else if material.ends_with("Limestone")
            || material.ends_with("Stone")
            || material == "Marble"
        {
            Some(2)
        } else if material == "Glass" || (wall.contains("GLASS") && !wall.contains("MASONRY")) {
            Some(if wall.contains("STONE") { 7 } else { 6 })
        } else if wall.contains("STONE") {
            Some(2)
        } else if wall.contains("TERRA COTTA") {
            Some(1)
        } else if wall.contains("CONCRETE") {
            Some(5)
        } else if wall.contains("MASONRY") {
            Some(0)
        } else {
            None
        }
    }

    fn floors(&self, bin: u32, height: f32) -> Option<u16> {
        // 1114 Avenue of the Americas is the 47-storey tower on a shared lot.
        if self.numbldgs != Some(1) && bin != 1_034_196 {
            return None;
        }
        let count = self.numfloors?.round();
        if !(2.5..=5.5).contains(&(height / count)) {
            return None;
        }
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "plausible Manhattan storey count"
        )]
        Some(count as u16)
    }
}

pub struct Pilot {
    shells: Shells,
    profiles: BTreeMap<u32, Profile>,
    used: BTreeSet<u32>,
    materials: usize,
    floors: usize,
    mismatches: usize,
}

impl Pilot {
    pub fn read(profiles: &str, paths: &[String]) -> Result<Self, String> {
        let mut shells = Shells::new();
        for path in paths {
            tiles::load(path, &mut shells).map_err(|e| format!("read {path}: {e}"))?;
        }
        let raw = fs::read(profiles).map_err(|e| e.to_string())?;
        let profiles =
            serde_json::from_slice(&raw).map_err(|e| format!("parse {profiles}: {e}"))?;
        Ok(Self {
            shells,
            profiles,
            used: BTreeSet::new(),
            materials: 0,
            floors: 0,
            mismatches: 0,
        })
    }

    pub fn attach(&mut self, bin: u32, building: &mut Building) {
        let Some(faces) = self.shells.get(&bin) else {
            return;
        };
        if bin == 1_000_000 {
            return;
        }
        let mut min = Vec3::splat(f32::INFINITY);
        let mut max = Vec3::splat(f32::NEG_INFINITY);
        for &p in faces.iter().flatten() {
            min = min.min(p);
            max = max.max(p);
        }
        let height = max.y - min.y;
        let shift = (Vec2::new(min.x, min.z) - building.min)
            .abs()
            .max((Vec2::new(max.x, max.z) - building.max).abs())
            .max_element();
        if FRONTAGE.contains(&bin) {
            println!(
                "{bin} bounds {min:.1} to {max:.1}, edge error {shift:.2}, height {height:.1} vs {:.1}",
                building.height_m
            );
        }
        if shift > 4.0
            || height < 4.0
            || (height - building.height_m).abs() > (building.height_m * 0.12).max(5.0)
        {
            self.mismatches += 1;
            return;
        }
        self.used.insert(bin);
        let profile = self.profiles.get(&bin);
        if let Some(style) = profile.and_then(Profile::style) {
            building.style = style;
            self.materials += 1;
        }
        let floors = if let Some(count) = profile.and_then(|p| p.floors(bin, height)) {
            self.floors += 1;
            count
        } else {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "positive building height below 700 metres"
            )]
            {
                (height / 3.6).round().max(1.0) as u16
            }
        };
        let mut faces = self.shells.remove(&bin).expect("matched survey");
        // The two surveys have a small horizontal datum offset. Register
        // the shell by translation only, keeping setbacks and dimensions.
        let delta = (building.min + building.max - Vec2::new(min.x + max.x, min.z + max.z)) * 0.5;
        for v in faces.iter_mut().flatten() {
            *v += Vec3::new(delta.x, -min.y, delta.y);
            if v.y < 0.03 {
                v.y = 0.0;
            }
        }
        // Drop the underside of the solid so it cannot collide with the playfield.
        faces.retain(|&[a, b, c]| {
            a.y.max(b.y).max(c.y) > 0.0 && (b - a).cross(c - a).length_squared() > 1e-8
        });
        building.height_m = height;
        building.survey = Some(Box::new(Survey { bin, floors, faces }));
    }

    pub fn report(&self) -> Result<(), String> {
        println!(
            "Bryant Park: {} surveyed buildings, {} material matches, {} PLUTO floor counts, {} rejected comparisons, {} unused BINs",
            self.used.len(),
            self.materials,
            self.floors,
            self.mismatches,
            self.shells.len()
        );
        let missing: Vec<_> = FRONTAGE.filter(|bin| !self.used.contains(bin)).collect();
        if missing.is_empty() {
            Ok(())
        } else {
            Err(format!(
                "missing or conflicting 42nd Street survey: {missing:?}"
            ))
        }
    }
}
