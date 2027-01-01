//! Three independent snapshots of the player's position, view and rip count.

use bevy::log::warn;
use bevy::prelude::*;

use crate::settings;
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

/// A fight to carry on: the player's place and view, and the count.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Saved {
    pub position: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub ripped: u32,
}

impl Saved {
    fn valid(self) -> bool {
        self.position.is_finite() && self.yaw.is_finite() && self.pitch.is_finite()
    }
}

/// What the next fight starts from: a saved game, or a new one.
#[derive(Resource, Default)]
pub struct Start(pub Option<Saved>);

/// Keep the fight now.
#[derive(Message, Clone, Copy, Debug)]
pub struct SaveGame(pub Slot);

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
    saved.valid().then_some(saved)
}

#[must_use]
pub fn text(saved: &Saved) -> String {
    let Vec3 { x, y, z } = saved.position;
    format!(
        "position={x},{y},{z}\nyaw={}\npitch={}\nripped={}\n",
        saved.yaw, saved.pitch, saved.ripped
    )
}

/// Each slot has its own file. Slot 1 keeps the original filename.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    One,
    Two,
    Three,
}

impl Slot {
    pub const ALL: [Self; 3] = [Self::One, Self::Two, Self::Three];

    #[must_use]
    pub const fn number(self) -> usize {
        self as usize + 1
    }

    const fn file(self) -> &'static str {
        match self {
            Self::One => "save",
            Self::Two => "save2",
            Self::Three => "save3",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Entry {
    Empty,
    Ready(Saved),
    Unreadable,
}

impl Entry {
    fn read(path: &Path) -> Self {
        match fs::read_to_string(path) {
            Ok(data) => parse(&data).map_or_else(
                || {
                    warn!("save: {}: invalid data", path.display());
                    Self::Unreadable
                },
                Self::Ready,
            ),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Self::Empty,
            Err(e) => {
                warn!("save: {}: {e}", path.display());
                Self::Unreadable
            }
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Status {
    Started,
    Saved,
    Failed(Slot),
}

/// The last successfully written or loaded snapshot in each slot.
#[derive(Resource)]
pub struct SaveSlots {
    directory: Option<PathBuf>,
    entries: [Entry; 3],
    active: Slot,
    pub(crate) status: Status,
}

impl SaveSlots {
    #[must_use]
    pub fn load(directory: Option<PathBuf>) -> Self {
        let entries = Slot::ALL.map(|slot| {
            directory
                .as_ref()
                .map_or(Entry::Empty, |dir| Entry::read(&dir.join(slot.file())))
        });
        Self {
            directory,
            entries,
            active: Slot::One,
            status: Status::Started,
        }
    }

    #[must_use]
    pub fn entry(&self, slot: Slot) -> Entry {
        self.entries[slot as usize]
    }

    #[must_use]
    pub fn active(&self) -> Slot {
        self.active
    }

    #[must_use]
    pub fn can_continue(&self) -> bool {
        self.entries
            .iter()
            .any(|entry| matches!(entry, Entry::Ready(_)))
    }

    /// Choosing a slot for a new game leaves its previous snapshot intact until the first save.
    pub fn begin(&mut self, slot: Slot) {
        self.active = slot;
        self.status = Status::Started;
    }

    /// A manual save changes the autosave destination only if the write succeeded.
    pub fn store(&mut self, slot: Slot, saved: Saved) {
        let result = self
            .directory
            .as_ref()
            .ok_or_else(|| io::Error::other("no configuration directory"))
            .and_then(|dir| replace(&dir.join(slot.file()), &saved));
        if let Err(err) = result {
            warn!("save: slot {}: {err}", slot.number());
            self.status = Status::Failed(slot);
            return;
        }
        self.entries[slot as usize] = Entry::Ready(saved);
        self.active = slot;
        self.status = Status::Saved;
    }
}

// Write beside the destination so replacement is a single filesystem rename.
// A failed write or interrupted process leaves the previous snapshot intact.
fn replace(path: &Path, saved: &Saved) -> io::Result<()> {
    if !saved.valid() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "non-finite player pose",
        ));
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let temp = path.with_extension(format!("{}.tmp", std::process::id()));
    let result = (|| {
        let mut file = fs::File::create(&temp)?;
        file.write_all(text(saved).as_bytes())?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}
