use super::{CondensationConfig, Shoulders};
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology, VertexAttributeValues},
    prelude::*,
};
use combat::FlightState;
use std::collections::VecDeque;

const CAPACITY: usize = 48;
const STEP: f32 = 0.15;
const SEGMENTS: u16 = 96;
const VERTICES: usize = (SEGMENTS as usize + 1) * 2;

pub(super) fn mesh() -> Mesh {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    let uvs = (0..=SEGMENTS).flat_map(|i| {
        let t = f32::from(i) / f32::from(SEGMENTS);
        [[-1., t], [1., t]]
    });
    let indices = (0..SEGMENTS).flat_map(|i| {
        let a = i * 2;
        [a, a + 1, a + 2, a + 2, a + 1, a + 3]
    });
    mesh.insert_indices(Indices::U16(indices.collect()));
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.; 3]; VERTICES]);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs.collect::<Vec<_>>());
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.; 4]; VERTICES]);
    mesh
}

#[derive(Resource, Default)]
pub(super) struct Path {
    previous: Option<Shoulders>,
    // Newest first. Both shoulders use the same travelled body distance, so
    // banking and turning in place never make one side emit independently.
    samples: VecDeque<[Vec3; 2]>,
    head: [Vec3; 2],
    residual: f32,
    available: f32,
    flow: f32,
    opacity: f32,
    fade: f32,
    length: f32,
    width: f32,
    turbulence: f32,
}

impl Path {
    pub(super) fn clear(&mut self) {
        self.previous = None;
        self.samples.clear();
        self.available = 0.;
        self.flow = 0.;
        self.residual = 0.;
        self.fade = 0.;
    }

    pub(super) fn visible(&self) -> bool {
        self.available > 0.02 && self.opacity * self.fade > 0.0001
    }

    pub(super) fn advance(
        &mut self,
        now: Shoulders,
        flight: &FlightState,
        config: &CondensationConfig,
        dt: f32,
    ) {
        let Some(last) = self.previous.replace(now) else {
            return;
        };
        let distance = now.center.distance(last.center);
        let speed = distance / dt;
        let cfg = flight.config;
        if distance > 8. || speed > cfg.boost_speed * 1.6 {
            self.clear();
            self.previous = Some(now);
            return;
        }
        if !flight.is_flying() || speed <= config.minimum_speed {
            if self.samples.is_empty() {
                return;
            }
            self.fade = (self.fade - dt / config.dissipation_time.max(0.001)).max(0.);
            self.flow += dt * 1.4;
            if self.fade == 0. {
                self.available = 0.;
                self.samples.clear();
            }
            return;
        }

        // Start a fresh strip after a break, never join across an unrecorded gap.
        if self.samples.is_empty() || self.fade < 1. {
            self.samples.clear();
            self.samples.reserve(CAPACITY);
            self.samples.push_front(last.roots);
            self.flow = 0.;
            self.residual = 0.;
            self.available = 0.;
        }
        let mut step = STEP - self.residual;
        while step <= distance {
            if self.samples.len() == CAPACITY {
                self.samples.pop_back();
            }
            self.samples.push_front(std::array::from_fn(|i| {
                last.roots[i].lerp(now.roots[i], step / distance)
            }));
            step += STEP;
        }
        self.residual = (distance + STEP - step).clamp(0., STEP);
        let history = u16::try_from(self.samples.len() - 1).expect("bounded path");
        self.available = f32::from(history) * STEP + self.residual;
        self.head = now.roots;
        self.flow += distance + dt * 1.4;
        self.fade = 1.;
        let cruise = ((speed - config.minimum_speed)
            / (cfg.cruise_speed - config.minimum_speed).max(0.01))
        .clamp(0., 1.);
        let boost = ((speed - cfg.cruise_speed) / (cfg.boost_speed - cfg.cruise_speed).max(0.01))
            .clamp(0., 1.);
        let bank = (flight.bank_angle().abs() / 0.45).min(1.);
        self.length = config.cruise_length.lerp(config.boost_length, boost);
        self.width = config.cruise_width.lerp(config.boost_width, boost);
        self.opacity = config.cruise_opacity.lerp(config.boost_opacity, boost)
            * cruise
            * cruise
            * (3. - 2. * cruise)
            * (1. + 0.15 * bank);
        self.turbulence = config.turbulence * (0.65 + 0.65 * boost + 0.35 * bank);
    }

    // Interpolate the short leading span separately. The rest are uniform
    // Catmull-Rom knots spaced by distance, independent of the render rate.
    fn point(&self, side: usize, distance: f32) -> Vec3 {
        if distance < self.residual {
            return self.head[side].lerp(self.samples[0][side], distance / self.residual);
        }
        let coord = (distance - self.residual) / STEP;
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let i = coord as usize;
        let at = |j: usize| self.samples[j.min(self.samples.len() - 1)][side];
        let b = at(i);
        let c = at(i + 1);
        let a = if i == 0 { b + (b - c) } else { at(i - 1) };
        let d = at(i + 2);
        let t = coord.fract();
        b + 0.5 * t * ((c - a) + t * ((2. * a - 5. * b + 4. * c - d) + t * (3. * (b - c) + d - a)))
    }

    pub(super) fn draw(&self, mesh: &mut Mesh, side: usize, eye: Vec3) {
        let length = self.length.min(self.available);
        let mut positions = [[0.; 3]; VERTICES];
        let mut flow = [[0.; 4]; VERTICES];
        let mut across = Vec3::ZERO;
        let mut point = self.head[side];
        let mut last = point;
        for i in 0..=SEGMENTS {
            let t = f32::from(i) / f32::from(SEGMENTS);
            let next = self.point(
                side,
                length * f32::from((i + 1).min(SEGMENTS)) / f32::from(SEGMENTS),
            );
            let tangent = (next - last).normalize_or_zero();
            let mut right = tangent.cross(eye - point).try_normalize().unwrap_or(across);
            if right.dot(across) < 0. {
                right = -right;
            }
            across = right;
            let spread = 0.48 + 0.52 * t.sqrt();
            let half = across * (self.width * spread * 0.5);
            let j = usize::from(i) * 2;
            positions[j] = (point - half).to_array();
            positions[j + 1] = (point + half).to_array();
            flow[j] = [
                self.flow - t * length,
                self.opacity * self.fade * (length / 0.65).min(1.),
                self.turbulence,
                if side == 0 { 2.7 } else { 19.3 },
            ];
            flow[j + 1] = flow[j];
            last = point;
            point = next;
        }
        if let Some(VertexAttributeValues::Float32x3(values)) =
            mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
        {
            values.copy_from_slice(&positions);
        }
        if let Some(VertexAttributeValues::Float32x4(values)) =
            mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR)
        {
            values.copy_from_slice(&flow);
        }
    }
}
