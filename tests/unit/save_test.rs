//! The saved game file: where the player stood, which way they looked, and the count.

use bevy::math::Vec3;
use menu::save::{Saved, parse, text};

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
