//! Message-driven procedural combat audio plugin integrated with `menu::audio::Mixer`.

mod synth;

pub use synth::Sfx;

use crate::schedule::RenderSet;
use bevy::{
    audio::{AddAudioSource, PlaybackMode, Volume},
    prelude::*,
};
use menu::audio::{Group, Mixer};
use synth::{Effect, Sounds};

/// Request a pitch-varied procedural sound effect routed through `Mixer`'s effects channel.
#[derive(Message, Clone, Copy, Debug)]
pub struct PlaySfx {
    pub kind: Sfx,
    pub pitch: f32,
    pub volume: f32,
}

impl PlaySfx {
    #[must_use]
    pub const fn new(kind: Sfx, pitch: f32, volume: f32) -> Self {
        Self {
            kind,
            pitch,
            volume,
        }
    }
}

pub struct AudioPlugin;

impl Plugin for AudioPlugin {
    fn build(&self, app: &mut App) {
        app.add_audio_source::<Effect>()
            .add_message::<PlaySfx>()
            .add_systems(Startup, synth::setup)
            .add_systems(Update, play_sfx.in_set(RenderSet::Audio));
    }
}

fn play_sfx(
    mut commands: Commands,
    sounds: Res<Sounds>,
    mixer: Res<Mixer>,
    mut tick: Local<u32>,
    mut requests: MessageReader<PlaySfx>,
) {
    let gain = mixer.into_inner().gain(Group::Effects);
    let sounds = sounds.into_inner();
    for req in requests.read() {
        let jitter = match *tick % 5 {
            0 => -0.06,
            1 => 0.04,
            2 => -0.02,
            3 => 0.07,
            _ => 0.01,
        };
        *tick = tick.wrapping_add(1);
        commands.spawn((
            AudioPlayer(sounds.handle(req.kind)),
            PlaybackSettings {
                mode: PlaybackMode::Despawn,
                speed: (req.pitch + jitter).clamp(0.60, 1.45),
                volume: Volume::Linear(req.volume.clamp(0.1, 1.35) * gain),
                ..default()
            },
        ));
    }
}
