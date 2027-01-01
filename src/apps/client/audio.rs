//! Short, mono mechanical and steel impact effects. No external assets.
use bevy::{
    audio::{ChannelCount, SampleRate, Source},
    prelude::*,
    reflect::TypePath,
};
use std::{sync::Arc, time::Duration};

#[derive(Resource)]
pub struct Sounds {
    pub shot: Handle<Effect>,
    pub hit: Handle<Effect>,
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
        Some(Duration::from_millis(400))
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

pub fn setup(mut commands: Commands, mut assets: ResMut<Assets<Effect>>) {
    let mut seed = 71_u16;
    let mut low = 0.;
    let mut sample = |hit| {
        let data = (0..9600_u16)
            .map(|i| {
                let t = f32::from(i) / 24000.;
                let phase = t * std::f32::consts::TAU;
                if hit {
                    return 0.16
                        * ((phase * 1480.).sin() + 0.6 * (phase * 2135.).sin())
                        * (-12. * t).exp();
                }
                seed = seed.wrapping_mul(25173).wrapping_add(13849);
                let noise = f32::from(seed) / 32768. - 1.;
                low += (noise - low) * 0.24;
                0.42 * noise * (-83. * t).exp()
                    + (low * 0.64 + 0.35 * (phase * (122. - 200. * t)).sin()) * (-23. * t).exp()
            })
            .collect();
        assets.add(Effect(data))
    };
    commands.insert_resource(Sounds {
        shot: sample(false),
        hit: sample(true),
    });
}
