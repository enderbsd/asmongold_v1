//! Zero-asset procedural synthesis for combat sound effects.

use bevy::{
    audio::{ChannelCount, SampleRate, Source},
    prelude::*,
    reflect::TypePath,
};
use std::{sync::Arc, time::Duration};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sfx {
    Strain,
    Grab,
    Rip,
    Release,
    Dash,
    Charge,
    Boom,
    Land,
}

#[derive(Resource)]
pub struct Sounds {
    strain: Handle<Effect>,
    grab: Handle<Effect>,
    rip: Handle<Effect>,
    release: Handle<Effect>,
    dash: Handle<Effect>,
    charge: Handle<Effect>,
    boom: Handle<Effect>,
    land: Handle<Effect>,
}

impl Sounds {
    pub fn handle(&self, sfx: Sfx) -> Handle<Effect> {
        match sfx {
            Sfx::Strain => self.strain.clone(),
            Sfx::Grab => self.grab.clone(),
            Sfx::Rip => self.rip.clone(),
            Sfx::Release => self.release.clone(),
            Sfx::Dash => self.dash.clone(),
            Sfx::Charge => self.charge.clone(),
            Sfx::Boom => self.boom.clone(),
            Sfx::Land => self.land.clone(),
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
                Sfx::Strain => {
                    let rise = (t / 0.42).min(1.);
                    let env = (rise * std::f32::consts::PI).sin();
                    let creak = (phase * (66. + 125. * t) + 2. * (phase * 12.).sin()).sin();
                    (low * 0.65 + creak * 0.26) * env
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
                Sfx::Release => {
                    let env = (-110. * (t - 0.09).powi(2)).exp();
                    let whip = (phase * (240. - 280. * t)).sin() * 0.28;
                    (mid * 0.60 + whip) * env
                }
                Sfx::Dash => {
                    let env = (-140. * (t - 0.07).powi(2)).exp();
                    (mid * 0.48 + low * 0.38) * env
                }
                Sfx::Charge => {
                    let env = (t / 0.52).min(1.) * (1. - (t - 0.44).max(0.) / 0.10).clamp(0., 1.);
                    let sub = (phase * (48. + 78. * t)).sin();
                    let shimmer = (phase * (144. + 220. * t) + (phase * 9.).sin()).sin();
                    (0.55 * sub + 0.24 * shimmer + 0.22 * low) * env * 0.85
                }
                Sfx::Boom => {
                    let crack = mid * 0.82 * (-24. * t).exp();
                    let shock = (phase * (96. + 260. * (-28. * t).exp())).sin() * (-10. * t).exp();
                    let sub = (phase * (54. - 28. * t)).sin() * (-5.5 * t).exp();
                    let whoosh = low * 0.50 * (-5.2 * (t - 0.14).powi(2) * 14.).exp();
                    (0.52 * shock + 0.62 * sub + 0.55 * crack + whoosh).clamp(-0.98, 0.98)
                }
                Sfx::Land => {
                    let thump = (phase * (78. - 56. * t)).sin() * (-14. * t).exp();
                    let dust = low * 0.46 * (-11. * t).exp();
                    (0.68 * thump + dust).clamp(-0.95, 0.95)
                }
            }
        })
        .collect()
}

pub fn setup(mut commands: Commands, mut assets: ResMut<Assets<Effect>>) {
    commands.insert_resource(Sounds {
        strain: assets.add(Effect(synth(Sfx::Strain, 71))),
        grab: assets.add(Effect(synth(Sfx::Grab, 193))),
        rip: assets.add(Effect(synth(Sfx::Rip, 317))),
        release: assets.add(Effect(synth(Sfx::Release, 911))),
        dash: assets.add(Effect(synth(Sfx::Dash, 1087))),
        charge: assets.add(Effect(synth(Sfx::Charge, 1301))),
        boom: assets.add(Effect(synth(Sfx::Boom, 1607))),
        land: assets.add(Effect(synth(Sfx::Land, 1933))),
    });
}
