//! The settings file: a `name=value` line each, rewritten one value at a time.

use menu::fov::{DEFAULT, FOV_MAX, FOV_MIN, Fov};
use menu::settings::{value_in, with_value};

#[test]
fn a_value_is_found_by_its_name_alone() {
    let kept = "ui_scale=125\n  audio_master=40,on \nwindow=DP-1,0,0,0,10,10\n";
    assert_eq!(value_in(kept, "ui_scale"), Some("125"));
    assert_eq!(value_in(kept, "audio_master"), Some("40,on"));
    assert_eq!(value_in(kept, "audio"), None);
    assert_eq!(value_in(kept, "fov"), None);
}

#[test]
fn a_value_is_replaced_or_removed_and_the_others_kept() {
    let kept = "ui_scale=125\nfov=70\n";
    let changed = with_value(kept, "fov", Some("80"));
    assert_eq!(value_in(&changed, "fov"), Some("80"));
    assert_eq!(value_in(&changed, "ui_scale"), Some("125"));
    assert_eq!(changed.matches("fov=").count(), 1);
    let removed = with_value(&changed, "ui_scale", None);
    assert_eq!(value_in(&removed, "ui_scale"), None);
    assert_eq!(value_in(&removed, "fov"), Some("80"));
}

#[test]
fn a_kept_field_of_view_reads_back_within_what_the_settings_offer() {
    assert_eq!(Fov::kept(Some("75")), Fov(75.0));
    assert_eq!(Fov::kept(Some("75")).setting(), "75");
    assert_eq!(Fov::kept(Some("5")), Fov(FOV_MIN));
    assert_eq!(Fov::kept(Some("200")), Fov(FOV_MAX));
    assert_eq!(Fov::kept(Some("wide")), Fov(DEFAULT));
    assert_eq!(Fov::kept(None), Fov(DEFAULT));
}
