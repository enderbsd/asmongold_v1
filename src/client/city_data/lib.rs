//! Compact 1:1 scale city binary format, WGS84 tangent-plane projection, and footprint queries.

#![forbid(unsafe_code)]

pub mod mesh;

pub use bevy_math::{DVec3, Vec2, Vec3};
pub use mesh::{
    ChunkMesh, ChunkMeshes, build_chunk_meshes, build_ground_mesh, build_skyline_mesh,
    simplify_ring,
};

use std::fmt;

pub const MAGIC: [u8; 8] = *b"CITY0002";
const SURVEY_FLAG: u8 = 0x80;
pub const CHUNK_SIZE: f32 = 256.0;

/// Bryant Park (42nd St & 5th/6th Ave) mapped to world `(0, 0)`.
pub const ORIGIN_LAT: f64 = 40.7536;
pub const ORIGIN_LON: f64 = -73.9832;
const EARTH_RADIUS_M: f64 = 6_378_137.0;

#[derive(Clone, Debug)]
pub struct Survey {
    pub bin: u32,
    pub floors: u16,
    /// Grounded, outward-facing triangles in Bevy world metres.
    pub faces: Vec<[Vec3; 3]>,
}

#[derive(Clone, Debug)]
pub struct Building {
    pub height_m: f32,
    pub style: u8,
    pub ring: Vec<Vec2>,
    pub min: Vec2,
    pub max: Vec2,
    pub survey: Option<Box<Survey>>,
}

impl Building {
    #[must_use]
    pub fn new(height_m: f32, style: u8, ring: Vec<Vec2>) -> Self {
        let mut min = Vec2::splat(f32::INFINITY);
        let mut max = Vec2::splat(f32::NEG_INFINITY);
        for &p in &ring {
            min = min.min(p);
            max = max.max(p);
        }
        Self {
            height_m,
            style,
            ring,
            min,
            max,
            survey: None,
        }
    }

    #[must_use]
    pub fn contains_point(&self, point: Vec2, margin: f32) -> bool {
        if point.x < self.min.x - margin
            || point.x > self.max.x + margin
            || point.y < self.min.y - margin
            || point.y > self.max.y + margin
        {
            return false;
        }
        if point_in_polygon(point, &self.ring) {
            return true;
        }
        if margin <= 0. {
            return false;
        }
        let m2 = margin * margin;
        let n = self.ring.len();
        for i in 0..n {
            let a = self.ring[i];
            let b = self.ring[(i + 1) % n];
            if dist_sq_segment(point, a, b) <= m2 {
                return true;
            }
        }
        false
    }
}

#[derive(Clone, Debug)]
pub struct CityChunk {
    pub cx: i16,
    pub cz: i16,
    pub buildings: Vec<Building>,
}

#[derive(Clone, Debug, Default)]
pub struct CityMap {
    pub chunks: Vec<CityChunk>,
    pub land_rings: Vec<Vec<Vec2>>,
    pub park_rings: Vec<Vec<Vec2>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormatError {
    BadMagic,
    InvalidSurvey,
    UnexpectedEof,
}

impl fmt::Display for FormatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadMagic => f.write_str("invalid city binary magic header"),
            Self::InvalidSurvey => f.write_str("invalid building survey"),
            Self::UnexpectedEof => f.write_str("unexpected end of city binary data"),
        }
    }
}

impl std::error::Error for FormatError {}

/// Project WGS84 `(lon, lat)` degrees into local tangent-plane meters around Bryant Park.
/// `+X` points East; `-Y` (`-Z` in Bevy world) points North.
#[must_use]
pub fn project_wgs84(lon: f64, lat: f64) -> Vec2 {
    let cos_lat = ORIGIN_LAT.to_radians().cos();
    let x = (lon - ORIGIN_LON).to_radians() * EARTH_RADIUS_M * cos_lat;
    let z = -(lat - ORIGIN_LAT).to_radians() * EARTH_RADIUS_M;
    #[expect(
        clippy::cast_possible_truncation,
        reason = "local Manhattan tangent-plane meters fit comfortably in f32"
    )]
    Vec2::new(x as f32, z as f32)
}

#[must_use]
pub fn chunk_coord(pos: Vec2) -> (i16, i16) {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "256m chunk indices over NYC stay well within i16"
    )]
    let cx = (pos.x / CHUNK_SIZE).floor() as i16;
    #[expect(
        clippy::cast_possible_truncation,
        reason = "256m chunk indices over NYC stay well within i16"
    )]
    let cz = (pos.y / CHUNK_SIZE).floor() as i16;
    (cx, cz)
}

#[must_use]
pub fn chunk_center(cx: i16, cz: i16) -> Vec2 {
    Vec2::new(
        (f32::from(cx) + 0.5) * CHUNK_SIZE,
        (f32::from(cz) + 0.5) * CHUNK_SIZE,
    )
}

impl CityMap {
    /// Returns true if `point` lies inside or within `margin` meters of any building in nearby chunks.
    #[must_use]
    pub fn is_inside_building(&self, point: Vec2, margin: f32) -> bool {
        let (cx, cz) = chunk_coord(point);
        for chunk in &self.chunks {
            if (chunk.cx - cx).abs() > 1 || (chunk.cz - cz).abs() > 1 {
                continue;
            }
            if chunk
                .buildings
                .iter()
                .any(|b| b.contains_point(point, margin))
            {
                return true;
            }
        }
        false
    }

    #[must_use]
    pub fn building_count(&self) -> usize {
        self.chunks.iter().map(|c| c.buildings.len()).sum()
    }

    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.building_count() * 40 + 4096);
        out.extend_from_slice(&MAGIC);
        push_u32(&mut out, self.chunks.len());
        push_u32(&mut out, self.land_rings.len());
        push_u32(&mut out, self.park_rings.len());

        for chunk in &self.chunks {
            out.extend_from_slice(&chunk.cx.to_le_bytes());
            out.extend_from_slice(&chunk.cz.to_le_bytes());
            push_u32(&mut out, chunk.buildings.len());
            let center = chunk_center(chunk.cx, chunk.cz);
            for b in &chunk.buildings {
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "clamped positive height in decimeters fits u16"
                )]
                let height_dm = (b.height_m.clamp(1.0, 6500.0) * 10.0).round() as u16;
                out.extend_from_slice(&height_dm.to_le_bytes());
                out.push(b.style | if b.survey.is_some() { SURVEY_FLAG } else { 0 });
                if let Some(survey) = &b.survey {
                    out.extend_from_slice(&survey.bin.to_le_bytes());
                    out.extend_from_slice(&survey.floors.to_le_bytes());
                    push_u32(&mut out, survey.faces.len());
                    for vertex in survey.faces.iter().flatten() {
                        for coord in vertex.to_array() {
                            out.extend_from_slice(&coord.to_le_bytes());
                        }
                    }
                }
                let count = u16::try_from(b.ring.len()).unwrap_or(u16::MAX);
                out.extend_from_slice(&count.to_le_bytes());
                for &p in b.ring.iter().take(usize::from(count)) {
                    let rel = (p - center) * 10.0;
                    #[expect(
                        clippy::cast_possible_truncation,
                        reason = "clamped decimeter offset fits i16"
                    )]
                    let dx = rel.x.clamp(-32_000.0, 32_000.0).round() as i16;
                    #[expect(
                        clippy::cast_possible_truncation,
                        reason = "clamped decimeter offset fits i16"
                    )]
                    let dz = rel.y.clamp(-32_000.0, 32_000.0).round() as i16;
                    out.extend_from_slice(&dx.to_le_bytes());
                    out.extend_from_slice(&dz.to_le_bytes());
                }
            }
        }

        for ring in &self.land_rings {
            encode_f32_ring(&mut out, ring);
        }
        for ring in &self.park_rings {
            encode_f32_ring(&mut out, ring);
        }
        out
    }

    /// Decode a `.city` binary payload.
    ///
    /// # Errors
    /// Returns [`FormatError`] for a bad header, invalid survey or truncated buffer.
    pub fn decode(bytes: &[u8]) -> Result<Self, FormatError> {
        let mut r = Reader(bytes);
        if r.take_bytes(8)? != MAGIC {
            return Err(FormatError::BadMagic);
        }
        let chunk_count = r.u32()? as usize;
        let land_count = r.u32()? as usize;
        let park_count = r.u32()? as usize;

        let mut chunks = Vec::with_capacity(chunk_count);
        for _ in 0..chunk_count {
            let cx = r.i16()?;
            let cz = r.i16()?;
            let b_count = r.u32()? as usize;
            let center = chunk_center(cx, cz);
            let mut buildings = Vec::with_capacity(b_count);
            for _ in 0..b_count {
                let height_m = f32::from(r.u16()?) * 0.1;
                let style = r.u8()?;
                let survey = (style & SURVEY_FLAG != 0).then(|| r.survey()).transpose()?;
                let v_count = usize::from(r.u16()?);
                let mut ring = Vec::with_capacity(v_count);
                for _ in 0..v_count {
                    let dx = f32::from(r.i16()?) * 0.1;
                    let dz = f32::from(r.i16()?) * 0.1;
                    ring.push(center + Vec2::new(dx, dz));
                }
                if ring.len() >= 3 {
                    let mut building = Building::new(height_m, style & !SURVEY_FLAG, ring);
                    building.survey = survey;
                    buildings.push(building);
                }
            }
            chunks.push(CityChunk { cx, cz, buildings });
        }

        let mut land_rings = Vec::with_capacity(land_count);
        for _ in 0..land_count {
            land_rings.push(r.f32_ring()?);
        }
        let mut park_rings = Vec::with_capacity(park_count);
        for _ in 0..park_count {
            park_rings.push(r.f32_ring()?);
        }
        Ok(Self {
            chunks,
            land_rings,
            park_rings,
        })
    }
}

fn push_u32(out: &mut Vec<u8>, value: usize) {
    let n = u32::try_from(value).unwrap_or(u32::MAX);
    out.extend_from_slice(&n.to_le_bytes());
}

fn encode_f32_ring(out: &mut Vec<u8>, ring: &[Vec2]) {
    push_u32(out, ring.len());
    for &p in ring {
        out.extend_from_slice(&p.x.to_le_bytes());
        out.extend_from_slice(&p.y.to_le_bytes());
    }
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take_bytes(&mut self, len: usize) -> Result<&'a [u8], FormatError> {
        if self.0.len() < len {
            return Err(FormatError::UnexpectedEof);
        }
        let (head, tail) = self.0.split_at(len);
        self.0 = tail;
        Ok(head)
    }

    fn u8(&mut self) -> Result<u8, FormatError> {
        Ok(self.take_bytes(1)?[0])
    }

    fn u16(&mut self) -> Result<u16, FormatError> {
        let b = self.take_bytes(2)?;
        Ok(u16::from_le_bytes([b[0], b[1]]))
    }

    fn i16(&mut self) -> Result<i16, FormatError> {
        let b = self.take_bytes(2)?;
        Ok(i16::from_le_bytes([b[0], b[1]]))
    }

    fn u32(&mut self) -> Result<u32, FormatError> {
        let b = self.take_bytes(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn f32(&mut self) -> Result<f32, FormatError> {
        let b = self.take_bytes(4)?;
        Ok(f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn survey(&mut self) -> Result<Box<Survey>, FormatError> {
        let bin = self.u32()?;
        let floors = self.u16()?;
        let count = self.u32()? as usize;
        if floors == 0 || count == 0 || bin == 0 {
            return Err(FormatError::InvalidSurvey);
        }
        if count > self.0.len() / 36 {
            return Err(FormatError::UnexpectedEof);
        }
        let mut faces = Vec::with_capacity(count);
        for _ in 0..count {
            let mut face = [Vec3::ZERO; 3];
            for p in &mut face {
                *p = Vec3::new(self.f32()?, self.f32()?, self.f32()?);
                if !p.is_finite() {
                    return Err(FormatError::InvalidSurvey);
                }
            }
            faces.push(face);
        }
        Ok(Box::new(Survey { bin, floors, faces }))
    }

    fn f32_ring(&mut self) -> Result<Vec<Vec2>, FormatError> {
        let len = self.u32()? as usize;
        let mut ring = Vec::with_capacity(len);
        for _ in 0..len {
            let x = self.f32()?;
            let y = self.f32()?;
            ring.push(Vec2::new(x, y));
        }
        Ok(ring)
    }
}

fn point_in_polygon(point: Vec2, ring: &[Vec2]) -> bool {
    let mut inside = false;
    let len = ring.len();
    if len < 3 {
        return false;
    }
    let mut prev = len - 1;
    for curr in 0..len {
        let va = ring[curr];
        let vb = ring[prev];
        let crosses = (va.y > point.y) != (vb.y > point.y);
        if crosses {
            let x_int = va.x + (point.y - va.y) * (vb.x - va.x) / (vb.y - va.y);
            if point.x < x_int {
                inside = !inside;
            }
        }
        prev = curr;
    }
    inside
}

fn dist_sq_segment(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let len_sq = ab.length_squared();
    if len_sq < 1e-6 {
        return p.distance_squared(a);
    }
    let t = ((p - a).dot(ab) / len_sq).clamp(0., 1.);
    p.distance_squared(a + ab * t)
}
