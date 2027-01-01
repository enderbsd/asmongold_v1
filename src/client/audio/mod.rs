//! Event-driven procedural combat audio plugin integrated with `menu::audio::Mixer`.

mod synth;

pub use synth::Sfx;

use crate::{
    events::{BlitzHitEvent, DashEvent, FlightEvent, RipEvent},
    schedule::RenderSet,
};
use bevy::{
    audio::{AddAudioSource, PlaybackMode, Volume},
    ecs::system::SystemParam,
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
            .add_systems(Startup, synth::setup)
            .add_systems(
                Update,
                (react_to_events, play_sfx).chain().in_set(RenderSet::Audio),
            );
    }
}

#[derive(SystemParam)]
struct AudioEvents<'w, 's> {
    flight: MessageReader<'w, 's, FlightEvent>,
    dash: MessageReader<'w, 's, DashEvent>,
    blitz: MessageReader<'w, 's, BlitzHitEvent>,
    rip: MessageReader<'w, 's, RipEvent>,
}

fn react_to_events(mut events: AudioEvents<'_, '_>, mut sfx: MessageWriter<PlaySfx>) {
    for ev in events.flight.read() {
        match *ev {
            FlightEvent::ChargeStarted { .. } => sfx.write(PlaySfx::new(Sfx::Charge, 0.86, 0.88)),
            FlightEvent::ChargePulse { progress, .. } => {
                sfx.write(PlaySfx::new(Sfx::Charge, 0.96 + 0.34 * progress, 0.96))
            }
            FlightEvent::TakeoffBoom { .. } => sfx.write(PlaySfx::new(Sfx::Boom, 0.92, 1.25)),
            FlightEvent::Landed { heavy, .. } => sfx.write(PlaySfx::new(
                Sfx::Land,
                if heavy { 0.82 } else { 1.04 },
                if heavy { 1.15 } else { 0.82 },
            )),
        };
    }
    for _ in events.dash.read() {
        sfx.write(PlaySfx::new(Sfx::Dash, 0.96, 0.92));
    }
    if events.blitz.read().count() > 0 {
        sfx.write(PlaySfx::new(Sfx::Dash, 0.78, 1.05));
    }
    for ev in events.rip.read() {
        let cue = match *ev {
            RipEvent::Grabbed => PlaySfx::new(Sfx::Grab, 0.94, 1.),
            RipEvent::Struggled => PlaySfx::new(Sfx::Strain, 1., 0.8),
            RipEvent::Snapped { .. } => PlaySfx::new(Sfx::Rip, 0.88, 1.12),
            RipEvent::Impact { kind, .. } => PlaySfx::new(Sfx::Strike(kind), 1., 1.25),
            RipEvent::ArmReleased => PlaySfx::new(Sfx::Release, 1.15, 0.58),
        };
        sfx.write(cue);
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
