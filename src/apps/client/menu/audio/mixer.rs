use bevy::prelude::Resource;

use crate::settings;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Channel {
    pub percent: u8,
    pub muted: bool,
}

impl Default for Channel {
    fn default() -> Self {
        Self {
            percent: 100,
            muted: false,
        }
    }
}

impl Channel {
    #[must_use]
    pub fn read(value: &str) -> Option<Self> {
        let (level, state) = value.split_once(',')?;
        let percent = level.parse::<u8>().ok()?;
        let muted = match state {
            "on" => false,
            "muted" => true,
            _ => return None,
        };
        (percent <= 100).then_some(Self { percent, muted })
    }

    #[must_use]
    pub fn written(self) -> String {
        let state = if self.muted { "muted" } else { "on" };
        format!("{},{state}", self.percent)
    }

    #[must_use]
    pub fn gain(self) -> f32 {
        if self.muted {
            0.0
        } else {
            f32::from(self.percent) / 100.0
        }
    }
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mixer {
    pub master: Channel,
    pub background: Channel,
    pub effects: Channel,
    pub gui: Channel,
}

const MASTER: &str = "audio_master";
const BACKGROUND: &str = "audio_background";
const EFFECTS: &str = "audio_effects";
const GUI: &str = "audio_gui";

impl Mixer {
    #[must_use]
    pub fn load() -> Self {
        let load = |key| {
            settings::get(key)
                .as_deref()
                .and_then(Channel::read)
                .unwrap_or_default()
        };
        Self {
            master: load(MASTER),
            background: load(BACKGROUND),
            effects: load(EFFECTS),
            gui: load(GUI),
        }
    }

    #[must_use]
    pub fn gain(self, group: Group) -> f32 {
        let gain = match group {
            Group::Background => self.background.gain() * 0.75,
            Group::Effects => self.effects.gain(),
            Group::Gui => self.gui.gain() * 3.0,
        };
        self.master.gain() * gain
    }

    pub(crate) fn keep(self, previous: Self) {
        for (key, channel, old) in [
            (MASTER, self.master, previous.master),
            (BACKGROUND, self.background, previous.background),
            (EFFECTS, self.effects, previous.effects),
            (GUI, self.gui, previous.gui),
        ] {
            if channel != old {
                settings::keep(key, Some(&channel.written()));
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Background,
    Effects,
    Gui,
}
