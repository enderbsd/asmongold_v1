//! Zero-asset procedural synthesis for combat sound effects.

use bevy::{
    audio::{ChannelCount, SampleRate, Source},
    prelude::*,
    reflect::TypePath,
};
use std::{sync::Arc, time::Duration};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sfx {
    Whoosh,
    Grab,
    Rip,
    Hit,
    Slam,
    Domino,
    Throw,
    Dash,
}

#[derive(Resource)]
pub struct Sounds {
    whoosh: Handle<Effect>,
    grab: Handle<Effect>,
    rip: Handle<Effect>,
    hit: Handle<Effect>,
    slam: Handle<Effect>,
    domino: Handle<Effect>,
    throw: Handle<Effect>,
    dash: Handle<Effect>,
}

impl Sounds {
    pub fn handle(&self, sfx: Sfx) -> Handle<Effect> {
        match sfx {
            Sfx::Whoosh => self.whoosh.clone(),
            Sfx::Grab => self.grab.clone(),
            Sfx::Rip => self.rip.clone(),
            Sfx::Hit => self.hit.clone(),
            Sfx::Slam => self.slam.clone(),
            Sfx::Domino => self.domino.clone(),
            Sfx::Throw => self.throw.clone(),
            Sfx::Dash => self.dash.clone(),
        }
    }
}

#[derive(Asset, TypePath)]
pub struct Effect(Arc<[f32]>);

pub struct Samples {
    data: Arc<[f32]>,
    at: usize,
}

impl Iterator for Samples {
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        let sample = *self.data.get(self.at)?;
        self.at += 1;
        Some(sample)
    }
}

impl Source for Samples {
    fn current_span_len(&self) -> Option<usize> {
        Some(self.data.len() - self.at)
    }
    fn channels(&self) -> ChannelCount {
        ChannelCount::MIN
    }
    fn sample_rate(&self) -> SampleRate {
        SampleRate::new(24_000).expect("nonzero sample rate")
    }
    fn total_duration(&self) -> Option<Duration> {
        Some(Duration::from_millis(540))
    }
}

impl Decodable for Effect {
    type Decoder = Samples;

    fn decoder(&self) -> Samples {
        Samples {
            data: self.0.clone(),
            at: 0,
        }
    }
}

fn synth(kind: Sfx, seed_start: u16) -> Arc<[f32]> {
    let mut seed = seed_start;
    let mut low = 0.;
    let mut mid = 0.;
    (0..12_960_u16)
        .map(|i| {
            let t = f32::from(i) / 24_000.;
            let phase = t * std::f32::consts::TAU;
            seed = seed.wrapping_mul(25_173).wrapping_add(13_849);
            let noise = f32::from(seed) / 32_768. - 1.;
            low += (noise - low) * 0.10;
            mid += (noise - mid) * 0.26;
            match kind {
                Sfx::Whoosh => {
                    let env = (-52. * (t - 0.17).powi(2)).exp();
                    let tone = (phase * (135. - 90. * t)).sin() * 0.22;
                    (low * 0.78 + tone) * env
                }
                Sfx::Grab => {
                    let env = (-32. * t).exp();
                    let thud = (phase * (165. - 200. * t)).sin();
                    (0.58 * thud + 0.46 * mid) * env * 0.90
                }
                Sfx::Rip => {
                    let tear = mid * 0.60 * (-10. * t).exp();
                    let pop = (phase * (88. + 360. * (-20. * t).exp())).sin() * (-13. * t).exp();
                    let sub = (phase * (62. - 36. * t)).sin() * (-8.5 * t).exp();
                    (0.56 * pop + 0.52 * sub + 0.48 * tear).clamp(-0.98, 0.98)
                }
                Sfx::Hit => {
                    let sub = (phase * (94. - 125. * t)).sin() * (-15. * t).exp();
                    let crack = mid * 0.76 * (-32. * t).exp();
                    let body = low * 0.72 * (-12. * t).exp();
                    (0.62 * sub + 0.52 * crack + 0.44 * body).clamp(-0.98, 0.98)
                }
                Sfx::Slam => {
                    let boom = (phase * (58. - 38. * t)).sin() * (-6.5 * t).exp();
                    let punch = (phase * (145. - 210. * t)).sin() * (-22. * t).exp();
                    let grit = (low * 0.75 + mid * 0.40) * (-9. * t).exp();
                    (0.68 * boom + 0.45 * punch + 0.52 * grit).clamp(-0.98, 0.98)
                }
                Sfx::Domino => {
                    let sub = (phase * (74. - 55. * t)).sin() * (-12. * t).exp();
                    let rumble = low * 0.78 * (-10. * t).exp();
                    (0.58 * sub + 0.58 * rumble).clamp(-0.96, 0.96)
                }
                Sfx::Throw => {
                    let env = (-110. * (t - 0.09).powi(2)).exp();
                    let whip = (phase * (240. - 280. * t)).sin() * 0.28;
                    (mid * 0.60 + whip) * env
                }
                Sfx::Dash => {
                    let env = (-140. * (t - 0.07).powi(2)).exp();
                    (mid * 0.48 + low * 0.38) * env
                }
            }
        })
        .collect()
}

pub fn setup(mut commands: Commands, mut assets: ResMut<Assets<Effect>>) {
    commands.insert_resource(Sounds {
        whoosh: assets.add(Effect(synth(Sfx::Whoosh, 71))),
        grab: assets.add(Effect(synth(Sfx::Grab, 193))),
        rip: assets.add(Effect(synth(Sfx::Rip, 317))),
        hit: assets.add(Effect(synth(Sfx::Hit, 509))),
        slam: assets.add(Effect(synth(Sfx::Slam, 641))),
        domino: assets.add(Effect(synth(Sfx::Domino, 733))),
        throw: assets.add(Effect(synth(Sfx::Throw, 911))),
        dash: assets.add(Effect(synth(Sfx::Dash, 1087))),
    });
}
