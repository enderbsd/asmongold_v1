use menu::ui::scale::{LEAST, MIN_POINTS, STEP, Scale, most};

const DECK: [u32; 2] = [1280, 800];

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

#[test]
fn the_deck_holds_its_fewest_points_at_125_percent() {
    assert!(close(most(DECK), 1.25), "{}", most(DECK));
    assert!(1280.0 / most(DECK) >= MIN_POINTS.0 && 800.0 / most(DECK) >= MIN_POINTS.1);
}

#[test]
fn the_most_is_a_whole_step_and_never_under_the_least() {
    assert!(close(most([2560, 1440]), 2.25));
    assert!(close(most([1024, 640]), LEAST));
    assert!(close(most([640, 480]), LEAST));
    let steps = most([1920, 1080]) / STEP;
    assert!(close(steps, steps.round()), "{steps}");
}

#[test]
fn the_systems_scale_is_held_to_what_the_window_allows() {
    let automatic = Scale::default();
    assert!(close(automatic.effective(2.083_333, DECK), 1.25));
    assert!(close(automatic.effective(1.0, [2560, 1440]), 1.0));
    assert!(close(automatic.effective(0.5, DECK), LEAST));
}

#[test]
fn a_choice_the_window_cannot_hold_is_refused() {
    let chosen = Scale::kept(Some("150"));
    assert_eq!(chosen.chosen(), Some(1.5));
    assert!(close(chosen.effective(1.0, DECK), 1.25));
    assert!(close(chosen.effective(1.0, [2560, 1440]), 1.5));
}

#[test]
fn a_kept_choice_reads_back_and_nonsense_is_automatic() {
    for percent in ["100", "125", "205"] {
        assert_eq!(
            Scale::kept(Some(percent)).setting().as_deref(),
            Some(percent)
        );
    }
    assert_eq!(Scale::kept(Some("big")), Scale::default());
    assert_eq!(Scale::kept(None).setting(), None);
}
