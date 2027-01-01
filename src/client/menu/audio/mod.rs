//! The menus' sounds: the title screen's music, faded in and out with the screen, and the click of a pressed
//! button. Every level goes through the [`Mixer`].

pub mod background;
pub mod mixer;

use std::sync::Arc;

use bevy::audio::{
    AudioPlayer, AudioSink, AudioSinkPlayback, AudioSource, PlaybackSettings, Volume,
};
use bevy::prelude::{
    Assets, Commands, Component, Entity, Handle, Query, Res, ResMut, Resource, State, Time, With,
};
use bevy::time::Real;
use bevy_egui::{EguiOutput, PrimaryEguiContext};
use egui::output::OutputEvent;
use egui::{PlatformOutput, WidgetType};

use crate::Screen;
use background::Background;
pub use mixer::{Group, Mixer};

const GUI_CLICK: &[u8] = include_bytes!("gui/click.ogg");

/// Identifies an embedded audio clip by pointer identity.
#[derive(Clone, Copy, Debug)]
pub struct TrackId(pub &'static [u8]);

impl PartialEq for TrackId {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.0, other.0)
    }
}

impl Eq for TrackId {}

/// A track playing, at `level` of its own loudness and `volume` after the mixer.
pub struct Voice {
    pub id: u32,
    pub track: TrackId,
    group: Group,
    pub level: f32,
    pub volume: f32,
}

impl Voice {
    fn new(id: u32, track: TrackId, group: Group, level: f32, mixer: Mixer) -> Self {
        Self {
            id,
            track,
            group,
            level,
            volume: level * mixer.gain(group),
        }
    }

    fn set_level(&mut self, level: f32, mixer: Mixer) {
        self.level = level;
        self.apply_mixer(mixer);
    }

    fn apply_mixer(&mut self, mixer: Mixer) {
        self.volume = self.level * mixer.gain(self.group);
    }
}

/// The music's voices and the clips the menus play.
#[derive(Resource)]
pub struct Audio {
    background: Background,
    last_mixer: Mixer,
    title_screen: Handle<AudioSource>,
    click: Handle<AudioSource>,
}

/// The player of the music's voice of this id.
#[derive(Component)]
pub struct Music(u32);

fn clip(sources: &mut Assets<AudioSource>, bytes: &'static [u8]) -> Handle<AudioSource> {
    sources.add(AudioSource {
        bytes: Arc::from(bytes),
    })
}

pub(crate) fn setup(
    mut commands: Commands,
    mut sources: ResMut<Assets<AudioSource>>,
    mixer: Res<Mixer>,
) {
    commands.insert_resource(Audio {
        background: Background::default(),
        last_mixer: *mixer.into_inner(),
        title_screen: clip(&mut sources, background::TITLE_SCREEN.0),
        click: clip(&mut sources, GUI_CLICK),
    });
}

/// The title screen's music while it is up, faded in and out, each voice's player at its volume.
pub(crate) fn music(
    mut commands: Commands,
    (time, screen, mixer): (Res<Time<Real>>, Res<State<Screen>>, Res<Mixer>),
    mut audio: ResMut<Audio>,
    mut players: Query<(Entity, &Music, Option<&mut AudioSink>)>,
) {
    let mixer = *mixer;
    let want = (*screen.get() == Screen::Title).then_some(background::TITLE_SCREEN);
    audio.background.select(want, mixer);
    audio.background.fade(time.delta_secs(), mixer);
    if mixer != audio.last_mixer {
        audio.background.apply_mixer(mixer);
        audio.last_mixer = mixer;
    }
    for (entity, music, sink) in &mut players {
        match audio.background.voices().find(|voice| voice.id == music.0) {
            Some(voice) => {
                if let Some(mut sink) = sink {
                    sink.set_volume(Volume::Linear(voice.volume));
                }
            }
            None => commands.entity(entity).despawn(),
        }
    }
    for voice in audio.background.voices() {
        if !players.iter().any(|(_, music, _)| music.0 == voice.id) {
            commands.spawn((
                Music(voice.id),
                AudioPlayer(audio.title_screen.clone()),
                PlaybackSettings::LOOP.with_volume(Volume::Linear(voice.volume)),
            ));
        }
    }
}

/// A click for each frame a button was pressed in.
pub(crate) fn click(
    mut commands: Commands,
    (audio, mixer): (Res<Audio>, Res<Mixer>),
    outputs: Query<&EguiOutput, With<PrimaryEguiContext>>,
) {
    let gain = mixer.gain(Group::Gui);
    if gain > 0.0
        && outputs
            .iter()
            .any(|output| clicked(&output.platform_output))
    {
        commands.spawn((
            AudioPlayer(audio.click.clone()),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.32 * gain)),
        ));
    }
}

fn clicked(output: &PlatformOutput) -> bool {
    output.events.iter().any(button_click)
}

fn button_click(event: &OutputEvent) -> bool {
    let (OutputEvent::Clicked(info)
    | OutputEvent::DoubleClicked(info)
    | OutputEvent::TripleClicked(info)) = event
    else {
        return false;
    };
    info.enabled
        && matches!(
            info.typ,
            WidgetType::Button
                | WidgetType::Checkbox
                | WidgetType::RadioButton
                | WidgetType::SelectableLabel
                | WidgetType::CollapsingHeader
                | WidgetType::ComboBox
        )
}
