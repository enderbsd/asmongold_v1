//! The saved game: where the player stood, which way they looked, and the arms ripped, in a `name=value` file
//! beside the settings.

use bevy::log::warn;
use bevy::prelude::*;

use crate::settings;

const FILE: &str = "save";

/// A fight to carry on: the player's place and view, and the count.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Saved {
    pub position: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub ripped: u32,
}

/// The game on disk, as last loaded or kept: Continue is offered while there is one.
#[derive(Resource, Default)]
pub struct SavedGame(pub Option<Saved>);

/// What the next fight starts from: a saved game, or a new one.
#[derive(Resource, Default)]
pub struct Start(pub Option<Saved>);

/// Keep the fight now.
#[derive(Message, Clone, Copy, Debug, Default)]
pub struct SaveGame;

/// The saved game in `text`, where every field is there and finite.
#[must_use]
pub fn parse(text: &str) -> Option<Saved> {
    let field = |name| settings::value_in(text, name);
    let mut xyz = field("position")?
        .split(',')
        .map(|v| v.trim().parse::<f32>().ok());
    let position = Vec3::new(xyz.next()??, xyz.next()??, xyz.next()??);
    if xyz.next().is_some() {
        return None;
    }
    let saved = Saved {
        position,
        yaw: field("yaw")?.parse().ok()?,
        pitch: field("pitch")?.parse().ok()?,
        ripped: field("ripped")?.parse().ok()?,
    };
    (saved.position.is_finite() && saved.yaw.is_finite() && saved.pitch.is_finite())
        .then_some(saved)
}

#[must_use]
pub fn text(saved: &Saved) -> String {
    let Vec3 { x, y, z } = saved.position;
    format!(
        "position={x},{y},{z}\nyaw={}\npitch={}\nripped={}\n",
        saved.yaw, saved.pitch, saved.ripped
    )
}

#[must_use]
pub fn load() -> Option<Saved> {
    let path = settings::path(FILE)?;
    match settings::read(&path) {
        Ok(text) if text.is_empty() => None,
        Ok(text) => {
            let saved = parse(&text);
            if saved.is_none() {
                warn!("save: {}: not a saved game", path.display());
            }
            saved
        }
        Err(e) => {
            warn!("save: {}: {e}", path.display());
            None
        }
    }
}

pub fn store(saved: &Saved) {
    let Some(path) = settings::path(FILE) else {
        warn!("save: nowhere to keep it (no HOME)");
        return;
    };
    if let Err(e) = settings::write(&path, &text(saved)) {
        warn!("save: {}: {e}", path.display());
    }
}
