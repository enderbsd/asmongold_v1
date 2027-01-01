//! Procedural zero-asset combat audio bank with deep GoW-weight hits, slams, and elastic rips.
use bevy::{
    audio::{ChannelCount, PlaybackMode, SampleRate, Source, Volume},
    prelude::*,
    reflect::TypePath,
};
use menu::audio::{Group, Mixer};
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
    pub slam: Handle<Effect>,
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

#[derive(Clone, Copy)]
enum Kind {
    Whoosh,
    Grab,
    Rip,
    Hit,
    Slam,
    Domino,
    Throw,
    Dash,
}

fn synth(kind: Kind, seed_start: u16) -> Arc<[f32]> {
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
                Kind::Whoosh => {
                    let env = (-52. * (t - 0.17).powi(2)).exp();
                    let tone = (phase * (135. - 90. * t)).sin() * 0.22;
                    (low * 0.78 + tone) * env
                }
                Kind::Grab => {
                    let env = (-32. * t).exp();
                    let thud = (phase * (165. - 200. * t)).sin();
                    (0.58 * thud + 0.46 * mid) * env * 0.90
                }
                Kind::Rip => {
                    // Heavy elastic fibrous tear + thunderous resonant pop!
                    let tear = mid * 0.60 * (-10. * t).exp();
                    let pop = (phase * (88. + 360. * (-20. * t).exp())).sin() * (-13. * t).exp();
                    let sub = (phase * (62. - 36. * t)).sin() * (-8.5 * t).exp();
                    (0.56 * pop + 0.52 * sub + 0.48 * tear).clamp(-0.98, 0.98)
                }
                Kind::Hit => {
                    let sub = (phase * (94. - 125. * t)).sin() * (-15. * t).exp();
                    let crack = mid * 0.76 * (-32. * t).exp();
                    let body = low * 0.72 * (-12. * t).exp();
                    (0.62 * sub + 0.52 * crack + 0.44 * body).clamp(-0.98, 0.98)
                }
                Kind::Slam => {
                    // Booming Plume-of-Prometheus ground shockwave slam!
                    let boom = (phase * (58. - 38. * t)).sin() * (-6.5 * t).exp();
                    let punch = (phase * (145. - 210. * t)).sin() * (-22. * t).exp();
                    let grit = (low * 0.75 + mid * 0.40) * (-9. * t).exp();
                    (0.68 * boom + 0.45 * punch + 0.52 * grit).clamp(-0.98, 0.98)
                }
                Kind::Domino => {
                    let sub = (phase * (74. - 55. * t)).sin() * (-12. * t).exp();
                    let rumble = low * 0.78 * (-10. * t).exp();
                    (0.58 * sub + 0.58 * rumble).clamp(-0.96, 0.96)
                }
                Kind::Throw => {
                    let env = (-110. * (t - 0.09).powi(2)).exp();
                    let whip = (phase * (240. - 280. * t)).sin() * 0.28;
                    (mid * 0.60 + whip) * env
                }
                Kind::Dash => {
                    let env = (-140. * (t - 0.07).powi(2)).exp();
                    (mid * 0.48 + low * 0.38) * env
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
        slam: assets.add(Effect(synth(Kind::Slam, 641))),
        domino: assets.add(Effect(synth(Kind::Domino, 733))),
        throw: assets.add(Effect(synth(Kind::Throw, 911))),
        dash: assets.add(Effect(synth(Kind::Dash, 1087))),
    });
}

static PITCH_TICK: AtomicU32 = AtomicU32::new(0);
/// The mixer's gain for effects, as `f32` bits: every effect is played at it (1.0 until the mixer says).
static GAIN: AtomicU32 = AtomicU32::new(0x3f80_0000);

/// The mixer's effects channel, for every effect played from now on.
pub fn follow_mixer(mixer: Res<Mixer>) {
    let gain = mixer.into_inner().gain(Group::Effects);
    GAIN.store(gain.to_bits(), Ordering::Relaxed);
}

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
            speed: (base_pitch + jitter).clamp(0.60, 1.45),
            volume: Volume::Linear(
                volume.clamp(0.1, 1.35) * f32::from_bits(GAIN.load(Ordering::Relaxed)),
            ),
            ..default()
        },
    ));
}
