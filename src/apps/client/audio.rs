//! Procedural zero-asset combat audio bank with pitch and volume modulation.
use bevy::{
    audio::{ChannelCount, PlaybackMode, SampleRate, Source, Volume},
    prelude::*,
    reflect::TypePath,
};
use std::{
    sync::{
        Arc,
        atomic::{AtomicU32, Ordering},
    },
    time::Duration,
};

#[derive(Resource)]
pub struct Sounds {
    pub whoosh: Handle<Effect>,
    pub grab: Handle<Effect>,
    pub rip: Handle<Effect>,
    pub hit: Handle<Effect>,
    pub domino: Handle<Effect>,
    pub throw: Handle<Effect>,
    pub dash: Handle<Effect>,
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
        Some(Duration::from_millis(420))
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

#[derive(Clone, Copy)]
enum Kind {
    Whoosh,
    Grab,
    Rip,
    Hit,
    Domino,
    Throw,
    Dash,
}

fn synth(kind: Kind, seed_start: u16) -> Arc<[f32]> {
    let mut seed = seed_start;
    let mut low = 0.;
    let mut mid = 0.;
    (0..10_080_u16)
        .map(|i| {
            let t = f32::from(i) / 24_000.;
            let phase = t * std::f32::consts::TAU;
            seed = seed.wrapping_mul(25_173).wrapping_add(13_849);
            let noise = f32::from(seed) / 32_768. - 1.;
            low += (noise - low) * 0.11;
            mid += (noise - mid) * 0.28;
            match kind {
                Kind::Whoosh => {
                    let env = (-95. * (t - 0.12).powi(2)).exp();
                    let tone = (phase * (145. - 110. * t)).sin() * 0.18;
                    (low * 0.72 + tone) * env
                }
                Kind::Grab => {
                    let env = (-38. * t).exp();
                    let thud = (phase * (180. - 240. * t)).sin();
                    (0.55 * thud + 0.45 * mid) * env * 0.85
                }
                Kind::Rip => {
                    // Elastic stretch crunch + resonant wet snap!
                    let tear = mid * 0.55 * (-14. * t).exp();
                    let pop = (phase * (95. + 320. * (-22. * t).exp())).sin() * (-18. * t).exp();
                    let sub = (phase * (68. - 40. * t)).sin() * (-12. * t).exp();
                    (0.52 * pop + 0.42 * sub + 0.48 * tear).clamp(-0.98, 0.98)
                }
                Kind::Hit => {
                    let sub = (phase * (105. - 140. * t)).sin() * (-19. * t).exp();
                    let crack = mid * 0.72 * (-36. * t).exp();
                    let body = low * 0.65 * (-15. * t).exp();
                    (0.56 * sub + 0.50 * crack + 0.40 * body).clamp(-0.98, 0.98)
                }
                Kind::Domino => {
                    let sub = (phase * (78. - 60. * t)).sin() * (-14. * t).exp();
                    let rumble = low * 0.75 * (-12. * t).exp();
                    (0.55 * sub + 0.55 * rumble).clamp(-0.95, 0.95)
                }
                Kind::Throw => {
                    let env = (-130. * (t - 0.08).powi(2)).exp();
                    let whip = (phase * (260. - 320. * t)).sin() * 0.25;
                    (mid * 0.58 + whip) * env
                }
                Kind::Dash => {
                    let env = (-160. * (t - 0.06).powi(2)).exp();
                    (mid * 0.45 + low * 0.35) * env
                }
            }
        })
        .collect()
}

pub fn setup(mut commands: Commands, mut assets: ResMut<Assets<Effect>>) {
    commands.insert_resource(Sounds {
        whoosh: assets.add(Effect(synth(Kind::Whoosh, 71))),
        grab: assets.add(Effect(synth(Kind::Grab, 193))),
        rip: assets.add(Effect(synth(Kind::Rip, 317))),
        hit: assets.add(Effect(synth(Kind::Hit, 509))),
        domino: assets.add(Effect(synth(Kind::Domino, 733))),
        throw: assets.add(Effect(synth(Kind::Throw, 911))),
        dash: assets.add(Effect(synth(Kind::Dash, 1087))),
    });
}

static PITCH_TICK: AtomicU32 = AtomicU32::new(0);

pub fn play_varied(commands: &mut Commands, effect: &Handle<Effect>, base_pitch: f32, volume: f32) {
    let n = PITCH_TICK.fetch_add(1, Ordering::Relaxed);
    let jitter = match n % 5 {
        0 => -0.06,
        1 => 0.04,
        2 => -0.02,
        3 => 0.07,
        _ => 0.01,
    };
    commands.spawn((
        AudioPlayer(effect.clone()),
        PlaybackSettings {
            mode: PlaybackMode::Despawn,
            speed: (base_pitch + jitter).clamp(0.65, 1.45),
            volume: Volume::Linear(volume.clamp(0.1, 1.3)),
            ..default()
        },
    ));
}
