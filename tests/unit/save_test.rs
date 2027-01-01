//! The saved game file: where the player stood, which way they looked, and the count.

use bevy::{prelude::*, state::app::StatesPlugin, time::TimeUpdateStrategy};
use gameplay::{MatchState, Player, PlayerInput, SavePlugin};
use menu::{
    Screen,
    save::{Entry, SaveGame, SaveSlots, Saved, Slot, parse, text},
    ui::{
        Overlay, settings_toggled,
        slots::{Action, Picker},
    },
};
use std::{fs, path::PathBuf, time::Duration};

const SAVED: Saved = Saved {
    position: Vec3::new(1234.567, 88.25, -0.1),
    yaw: -17.3,
    pitch: 0.42,
    ripped: 31,
};

#[test]
fn a_saved_game_reads_back_exactly() {
    assert_eq!(parse(&text(&SAVED)), Some(SAVED));
}

#[test]
fn unknown_lines_and_their_order_do_not_matter() {
    let file = "ripped=31\nversion=2\n  pitch=0.42 \nyaw=-17.3\nposition=1234.567, 88.25, -0.1\n";
    assert_eq!(parse(file), Some(SAVED));
}

#[test]
fn a_missing_or_garbled_field_is_no_saved_game() {
    let whole = text(&SAVED);
    for name in ["position", "yaw", "pitch", "ripped"] {
        let without = whole
            .lines()
            .filter(|line| !line.starts_with(name))
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(parse(&without), None, "without {name}");
    }
    assert_eq!(parse(&whole.replace("ripped=31", "ripped=-1")), None);
    assert_eq!(
        parse(&whole.replace("position=1234.567,", "position=")),
        None
    );
    assert_eq!(parse(&whole.replace("88.25", "88.25,4")), None);
    assert_eq!(parse(&whole.replace("yaw=-17.3", "yaw=NaN")), None);
    assert_eq!(parse(""), None);
}

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("supermaam-{name}-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }

    fn load(&self) -> SaveSlots {
        SaveSlots::load(Some(self.0.clone()))
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn three_slots_keep_independent_snapshots_across_restarts() {
    let folder = Folder::new("slots");
    assert!(!folder.load().can_continue());
    fs::write(folder.0.join("save"), text(&SAVED)).unwrap();
    let mut slots = folder.load();
    assert_eq!(slots.entry(Slot::One), Entry::Ready(SAVED));
    assert_eq!(slots.entry(Slot::Two), Entry::Empty);
    assert_eq!(slots.entry(Slot::Three), Entry::Empty);
    let second = Saved {
        yaw: 1.23,
        ripped: 2,
        ..SAVED
    };
    let third = Saved {
        position: Vec3::ZERO,
        ripped: 3,
        ..SAVED
    };
    slots.store(Slot::Two, SAVED);
    slots.store(Slot::Three, third);
    slots.store(Slot::Two, second);
    assert_eq!(slots.active(), Slot::Two);
    let read = folder.load();
    assert_eq!(
        Slot::ALL.map(|s| read.entry(s)),
        [SAVED, second, third].map(Entry::Ready)
    );
    assert_eq!(fs::read_dir(&folder.0).unwrap().count(), 3);
}

#[test]
fn damaged_files_and_failed_writes_cannot_replace_good_progress() {
    let folder = Folder::new("invalid");
    fs::write(folder.0.join("save"), "broken").unwrap();
    fs::create_dir(folder.0.join("save3")).unwrap();
    let mut slots = folder.load();
    assert_eq!(slots.entry(Slot::One), Entry::Unreadable);
    assert!(!slots.can_continue());
    slots.store(Slot::Two, SAVED);
    slots.store(Slot::Three, SAVED);
    assert_eq!(slots.active(), Slot::Two);
    assert_eq!(slots.entry(Slot::Three), Entry::Unreadable);
    slots.store(
        Slot::Two,
        Saved {
            pitch: f32::NAN,
            ..SAVED
        },
    );
    assert_eq!(slots.entry(Slot::Two), Entry::Ready(SAVED));
    assert_eq!(folder.load().entry(Slot::Two), Entry::Ready(SAVED));
    assert_eq!(fs::read_dir(&folder.0).unwrap().count(), 3);
}

fn session(folder: &Folder) -> App {
    let mut slots = folder.load();
    slots.begin(Slot::Two);
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin))
        .insert_state(Screen::Playing)
        .init_resource::<Overlay>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            250,
        )))
        .insert_resource(slots)
        .insert_resource(PlayerInput {
            yaw: SAVED.yaw,
            pitch: SAVED.pitch,
            ..default()
        })
        .insert_resource(MatchState {
            ripped: SAVED.ripped,
            ..default()
        })
        .add_message::<SaveGame>()
        .add_plugins(SavePlugin);
    app.world_mut()
        .spawn((Player, Transform::from_translation(SAVED.position)));
    app.update();
    app
}

#[test]
fn manual_save_while_paused_redirects_the_next_autosave_and_exit_save() {
    let folder = Folder::new("session");
    let mut app = session(&folder);
    *app.world_mut().resource_mut::<Overlay>() = Overlay::Settings;
    app.world_mut().write_message(SaveGame(Slot::Three));
    app.update();
    assert_eq!(folder.load().entry(Slot::Three), Entry::Ready(SAVED));
    app.world_mut().resource_mut::<MatchState>().ripped = 42;
    for _ in 0..130 {
        app.update();
    }
    assert_eq!(folder.load().entry(Slot::Three), Entry::Ready(SAVED));
    *app.world_mut().resource_mut::<Overlay>() = Overlay::None;
    for _ in 0..120 {
        app.update();
    }
    assert_eq!(
        folder.load().entry(Slot::Three),
        Entry::Ready(Saved {
            ripped: 42,
            ..SAVED
        })
    );
    app.world_mut().resource_mut::<MatchState>().ripped = 55;
    app.world_mut()
        .resource_mut::<NextState<Screen>>()
        .set(Screen::Title);
    app.update();
    app.world_mut().resource_mut::<MatchState>().ripped = 0;
    app.world_mut().write_message(AppExit::Success);
    app.update();
    let read = folder.load();
    assert_eq!(
        read.entry(Slot::Three),
        Entry::Ready(Saved {
            ripped: 55,
            ..SAVED
        })
    );
    assert_eq!(read.entry(Slot::One), Entry::Empty);
    assert_eq!(read.entry(Slot::Two), Entry::Empty);
}

#[test]
fn closing_the_window_keeps_only_the_selected_slot() {
    let folder = Folder::new("quit");
    let mut app = session(&folder);
    app.world_mut().write_message(AppExit::Success);
    app.update();
    let read = folder.load();
    assert_eq!(read.entry(Slot::Two), Entry::Ready(SAVED));
    assert_eq!(read.entry(Slot::One), Entry::Empty);
    assert_eq!(read.entry(Slot::Three), Entry::Empty);
}

#[test]
fn back_returns_to_the_menu_that_opened_the_slots() {
    for action in [Action::New, Action::Continue] {
        assert_eq!(
            settings_toggled(Overlay::Slots(Picker::new(action))),
            Overlay::None
        );
    }
    assert_eq!(
        settings_toggled(Overlay::Slots(Picker::new(Action::Save))),
        Overlay::Settings
    );
}
