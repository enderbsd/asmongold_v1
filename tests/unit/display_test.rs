//! The window sizes the settings step through: those the monitor holds, from whatever size the window has.

use menu::display::{PRESETS, pixels, sizes, step, within};

const FULL_HD: [u32; 2] = [1920, 1080];

#[test]
fn the_presets_are_in_the_order_they_are_stepped_through() {
    assert!(PRESETS.is_sorted_by_key(|size| pixels(*size)));
}

#[test]
fn a_monitor_offers_only_the_sizes_it_holds() {
    let offered: Vec<_> = sizes(FULL_HD).collect();
    assert_eq!(offered.last(), Some(&FULL_HD));
    assert!(
        offered
            .iter()
            .all(|size| size[0] <= 1920 && size[1] <= 1080)
    );
    assert!(!offered.contains(&[1920, 1200]));
    assert_eq!(sizes([1024, 640]).count(), 0);
}

#[test]
fn a_step_goes_to_the_neighbouring_preset_and_stops_at_the_ends() {
    assert_eq!(step(FULL_HD, [1600, 900], 1), Some(FULL_HD));
    assert_eq!(step(FULL_HD, [1600, 900], -1), Some([1366, 768]));
    assert_eq!(step(FULL_HD, FULL_HD, 1), None);
    assert_eq!(step(FULL_HD, [1280, 720], -1), None);
    assert_eq!(step(FULL_HD, [1600, 900], 0), None);
}

#[test]
fn a_dragged_window_steps_to_the_presets_either_side_of_it() {
    assert_eq!(step(FULL_HD, [1500, 850], 1), Some([1600, 900]));
    assert_eq!(step(FULL_HD, [1500, 850], -1), Some([1366, 768]));
    assert_eq!(step(FULL_HD, [1100, 700], -1), None);
}

#[test]
fn a_step_down_from_a_wide_low_window_gives_it_no_more_pixels() {
    let monitor = [2560, 1440];
    assert_eq!(step(monitor, [2000, 700], -1), Some([1366, 768]));
    assert_eq!(step(monitor, [2000, 700], 1), Some([1600, 900]));
}

#[test]
fn a_window_is_moved_only_as_far_as_keeps_it_on_its_monitor() {
    let corner = [1920, 0];
    assert_eq!(
        within([2000, 100], [1280, 720], corner, FULL_HD),
        [2000, 100]
    );
    assert_eq!(
        within([3000, 500], [1600, 900], corner, FULL_HD),
        [2240, 180]
    );
    assert_eq!(within([1800, -40], [1280, 720], corner, FULL_HD), [1920, 0]);
    assert_eq!(within([2000, 100], [2560, 1440], corner, FULL_HD), corner);
}
