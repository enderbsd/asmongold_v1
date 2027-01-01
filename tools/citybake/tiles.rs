//! Reader for the pinned NYC b3dm v1 tiles. These contain one untransformed,
//! indexed glTF 2 mesh with packed attributes and JSON-only batch tables.
use city_data::{DVec3, ORIGIN_LAT, ORIGIN_LON, Vec3};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs};

type Error = Box<dyn std::error::Error>;
pub type Shells = BTreeMap<u32, Vec<[Vec3; 3]>>;

struct Bytes<'a>(&'a [u8]);

impl<'a> Bytes<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], Error> {
        let (data, tail) = self.0.split_at_checked(n).ok_or("truncated tile")?;
        self.0 = tail;
        Ok(data)
    }

    fn length(&mut self) -> Result<usize, Error> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into()?) as usize)
    }

    fn header(&mut self, magic: &[u8], version: usize) -> Result<(), Error> {
        let len = self.0.len();
        if self.take(4)? != magic || self.length()? != version || self.length()? != len {
            return Err("unexpected tile header, version or size".into());
        }
        Ok(())
    }

    fn chunk(&mut self, kind: &[u8]) -> Result<&'a [u8], Error> {
        let len = self.length()?;
        if self.take(4)? != kind {
            return Err("unexpected GLB chunk".into());
        }
        self.take(len)
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
struct Features {
    rtc_center: [f64; 3],
    batch_length: usize,
}

#[derive(Deserialize)]
struct Batch {
    #[serde(rename = "BIN")]
    bins: Vec<String>,
}

// WGS84 east, up, south at the same origin as the footprint projection.
// Do the Earth-scale subtraction in f64 before converting to local metres.
fn projection(center: [f64; 3]) -> impl Fn(Vec3) -> Vec3 {
    let (sin_lon, cos_lon) = ORIGIN_LON.to_radians().sin_cos();
    let (sin_lat, cos_lat) = ORIGIN_LAT.to_radians().sin_cos();
    let east = DVec3::new(-sin_lon, cos_lon, 0.0);
    let up = DVec3::new(cos_lat * cos_lon, cos_lat * sin_lon, sin_lat);
    let south = east.cross(up);
    let e2 = 0.006_694_379_990_14;
    let radius = 6_378_137.0 / (1.0 - e2 * sin_lat * sin_lat).sqrt();
    let origin = radius * (up - DVec3::Z * (sin_lat * e2));
    let delta = DVec3::from_array(center) - origin;
    move |p| {
        // glTF Y-up to the tile's Earth-centred Z-up axes.
        let v = delta + Vec3::new(p.x, -p.z, p.y).as_dvec3();
        DVec3::new(v.dot(east), v.dot(up), v.dot(south)).as_vec3()
    }
}

fn size(n: &Value) -> Result<usize, Error> {
    Ok(usize::try_from(
        n.as_u64().ok_or("expected unsigned integer")?,
    )?)
}

fn attribute<'a>(
    gltf: &Value,
    data: &'a [u8],
    index: usize,
    component: u32,
    shape: &str,
    stride: usize,
) -> Result<&'a [u8], Error> {
    let a = &gltf["accessors"][index];
    let view = &gltf["bufferViews"][size(&a["bufferView"])?];
    let start = size(&view["byteOffset"])?;
    let len = size(&view["byteLength"])?;
    if a["type"] != shape
        || a["componentType"] != component
        || a["byteOffset"] != 0
        || !a["sparse"].is_null()
        || view["buffer"] != 0
        || !view["byteStride"].is_null()
        || size(&a["count"])?.checked_mul(stride) != Some(len)
    {
        return Err("unexpected NYC accessor layout".into());
    }
    data.get(start..)
        .and_then(|b| b.get(..len))
        .ok_or_else(|| "invalid buffer view".into())
}

fn read_mesh(
    mut bytes: Bytes,
    features: &Features,
    batch: &Batch,
    shells: &mut Shells,
) -> Result<(), Error> {
    bytes.header(b"glTF", 2)?;
    let gltf: Value = serde_json::from_slice(bytes.chunk(b"JSON")?)?;
    let data = bytes.chunk(b"BIN\0")?;
    let primitives = &gltf["meshes"][0]["primitives"];
    let prim = &primitives[0];
    if gltf["nodes"] != json!([{"mesh":0}])
        || prim["mode"] != 4
        || primitives.as_array().is_none_or(|p| p.len() != 1)
        || !bytes.0.is_empty()
        || batch.bins.len() != features.batch_length
    {
        return Err("unsupported NYC tile structure".into());
    }
    let bins = batch
        .bins
        .iter()
        .map(|s| s.parse::<u32>())
        .collect::<Result<Vec<_>, _>>()?;
    let indices = attribute(&gltf, data, size(&prim["indices"])?, 5123, "SCALAR", 2)?;
    let attrs = &prim["attributes"];
    let positions = attribute(&gltf, data, size(&attrs["POSITION"])?, 5126, "VEC3", 12)?;
    let ids = attribute(&gltf, data, size(&attrs["_BATCHID"])?, 5126, "SCALAR", 4)?;
    if !indices.len().is_multiple_of(6) || positions.len() / 3 != ids.len() {
        return Err("invalid triangle stream".into());
    }
    let project = projection(features.rtc_center);
    let mut vertices = Vec::new();
    for (xyz, id) in positions
        .as_chunks::<12>()
        .0
        .iter()
        .zip(ids.as_chunks::<4>().0)
    {
        let id = f32::from_le_bytes(*id);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "validated integral batch index"
        )]
        let index = id as usize;
        let bin = *bins.get(index).ok_or("bad batch ID")?;
        let local = Vec3::new(
            f32::from_le_bytes(xyz[..4].try_into()?),
            f32::from_le_bytes(xyz[4..8].try_into()?),
            f32::from_le_bytes(xyz[8..].try_into()?),
        );
        let p = project(local);
        if !p.is_finite() || id < 0.0 || id.fract() != 0.0 {
            return Err("invalid vertex or batch ID".into());
        }
        vertices.push((bin, p));
    }
    for tri in indices.as_chunks::<6>().0 {
        let mut face = [Vec3::ZERO; 3];
        let mut owner = None;
        for (p, idx) in face.iter_mut().zip(tri.as_chunks::<2>().0) {
            let index = usize::from(u16::from_le_bytes(*idx));
            let &(bin, vertex) = vertices.get(index).ok_or("bad vertex index")?;
            if owner.replace(bin).is_some_and(|prev| prev != bin) {
                return Err("triangle spans two buildings".into());
            }
            *p = vertex;
        }
        let [a, b, c] = face;
        if (b - a).cross(c - a).length_squared() > 1e-8 {
            shells
                .entry(owner.ok_or("empty triangle")?)
                .or_default()
                .push(face);
        }
    }
    Ok(())
}

pub fn load(path: &str, shells: &mut Shells) -> Result<(), Error> {
    let raw = fs::read(path)?;
    let mut tile = Bytes(&raw);
    tile.header(b"b3dm", 1)?;
    let feature_len = tile.length()?;
    let feature_binary = tile.length()?;
    let batch_len = tile.length()?;
    if feature_binary != 0 || tile.length()? != 0 {
        return Err("binary tile tables unsupported".into());
    }
    let features = serde_json::from_slice(tile.take(feature_len)?)?;
    let batch = serde_json::from_slice(tile.take(batch_len)?)?;
    read_mesh(tile, &features, &batch, shells)
}
