//! Short, mono glove swishes and padded impact effects. No external assets.
use bevy::{
    audio::{ChannelCount, SampleRate, Source},
    prelude::*,
    reflect::TypePath,
};
use std::{sync::Arc, time::Duration};

#[derive(Resource)]
pub struct Sounds {
    pub swing: Handle<Effect>,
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
                seed = seed.wrapping_mul(25173).wrapping_add(13849);
                let noise = f32::from(seed) / 32768. - 1.;
                low += (noise - low) * 0.14;
                if hit {
                    let thump = (phase * (112. - 135. * t)).sin();
                    (0.46 * thump + 0.65 * low) * (-22. * t).exp()
                } else {
                    low * 0.48 * (-180. * (t - 0.10).powi(2)).exp()
                }
            })
            .collect();
        assets.add(Effect(data))
    };
    commands.insert_resource(Sounds {
        swing: sample(false),
        hit: sample(true),
    });
}
