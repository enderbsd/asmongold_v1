//! Save the active fight before the title transition resets it, and on quit.
use crate::{
    player::{Player, PlayerInput},
    schedule::MatchState,
};
use bevy::prelude::*;
use menu::{
    Screen,
    save::{SaveGame, SaveSlots, Saved},
    ui::Overlay,
};

const AUTOSAVE_EVERY: f32 = 30.;

pub struct SavePlugin;

impl Plugin for SavePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnExit(Screen::Playing), leave)
            .add_systems(Last, keep);
    }
}

type Fight<'w, 's> = (
    Single<'w, 's, &'static Transform, With<Player>>,
    Res<'w, PlayerInput>,
    Res<'w, MatchState>,
);

fn snapshot((player, input, match_state): Fight<'_, '_>) -> Saved {
    let input = input.into_inner();
    Saved {
        position: player.into_inner().translation,
        yaw: input.yaw,
        pitch: input.pitch,
        ripped: match_state.into_inner().ripped,
    }
}

fn leave(fight: Fight<'_, '_>, mut slots: ResMut<SaveSlots>) {
    let slot = slots.active();
    slots.store(slot, snapshot(fight));
}

// Read manual requests after egui has run. A manual save takes priority over
// an autosave due in the same frame, so only the selected file is written.
fn keep(
    mut requests: MessageReader<SaveGame>,
    mut exits: MessageReader<AppExit>,
    (screen, overlay): (Res<State<Screen>>, Res<Overlay>),
    time: Res<Time<Virtual>>,
    mut since: Local<f32>,
    fight: Fight<'_, '_>,
    mut slots: ResMut<SaveSlots>,
) {
    let manual = requests.read().last().copied();
    let quitting = exits.read().count() > 0;
    if *screen.get() != Screen::Playing {
        *since = 0.;
        return;
    }
    if *overlay == Overlay::None {
        *since += time.delta_secs();
    }
    if manual.is_some() || quitting || *since >= AUTOSAVE_EVERY {
        let slot = manual.map_or(slots.active(), |request| request.0);
        slots.store(slot, snapshot(fight));
        *since = 0.;
    }
}
