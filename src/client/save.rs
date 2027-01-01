//! Keeping the fight: on the Save Game button, every 30 s of play, on leaving the fight, and on quitting.

use crate::{
    player::{Player, PlayerInput},
    schedule::{MatchState, RenderSet, fighting},
};
use bevy::prelude::*;
use menu::{
    Screen,
    save::{self, SaveGame, Saved, SavedGame},
};

/// Seconds of play between autosaves.
const AUTOSAVE_EVERY: f32 = 30.;

pub struct SavePlugin;

impl Plugin for SavePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnExit(Screen::Playing), ask_to_save)
            .add_systems(
                Update,
                (autosave.run_if(fighting), keep_on_request)
                    .chain()
                    // Before the reset that leaving the fight starts moves the player back to the start.
                    .before(RenderSet::Despawn),
            )
            .add_systems(Last, keep_on_quit);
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

fn keep(saved: Saved, saved_game: &mut SavedGame) {
    save::store(&saved);
    saved_game.0 = Some(saved);
}

fn ask_to_save(mut asks: MessageWriter<SaveGame>) {
    asks.write(SaveGame);
}

fn autosave(time: Res<Time>, mut since: Local<f32>, mut asks: MessageWriter<SaveGame>) {
    *since += time.into_inner().delta_secs();
    if *since >= AUTOSAVE_EVERY {
        *since = 0.;
        asks.write(SaveGame);
    }
}

fn keep_on_request(
    mut asks: MessageReader<SaveGame>,
    fight: Fight<'_, '_>,
    mut saved_game: ResMut<SavedGame>,
) {
    if asks.read().count() > 0 {
        keep(snapshot(fight), &mut saved_game);
    }
}

/// Closing the window while fighting: there is no next frame to save in.
fn keep_on_quit(
    mut exits: MessageReader<AppExit>,
    screen: Res<State<Screen>>,
    fight: Fight<'_, '_>,
    mut saved_game: ResMut<SavedGame>,
) {
    if exits.read().count() > 0 && *screen.into_inner().get() == Screen::Playing {
        keep(snapshot(fight), &mut saved_game);
    }
}
