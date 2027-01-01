use drill::{Drill, MAGAZINE, PLATES, vertical_speed};

#[test]
fn one_score_per_plate_and_no_clock_drift_after_finishing() {
    let mut range = Drill::default();
    for plate in 0..PLATES {
        range.advance(1., true);
        assert!(range.fire());
        assert!(range.strike(plate));
        assert!(!range.strike(plate));
    }
    assert!(range.finished());
    let end = range.elapsed;
    range.advance(5., true);
    assert_eq!(range.best, Some(end));
    assert!((range.elapsed - end).abs() < f32::EPSILON);
    assert!(!range.fire());
    range.restart();
    assert_eq!(range.hits(), 0);
    assert_eq!(range.best, Some(end));
    assert_eq!(range.ammo, MAGAZINE);
}

#[test]
fn cooldown_and_empty_magazine_prevent_extra_shots() {
    let mut range = Drill::default();
    for _ in 0..MAGAZINE {
        range.advance(0.2, true);
        assert!(range.fire());
        assert!(!range.fire());
    }
    range.advance(0.5, true);
    assert!(!range.fire());
    range.advance(0.51, true);
    assert!(range.fire());
    assert_eq!(range.ammo, MAGAZINE - 1);
}

#[test]
fn no_midair_jump_and_gravity_returns_to_ground() {
    let dt = 1. / 120.;
    let start = vertical_speed(0., true, true, dt);
    assert!(start > 0.);
    let mut v = start;
    for _ in 0..60 {
        v = vertical_speed(v, false, true, dt);
    }
    assert!(v < 0.);
    assert!(vertical_speed(v, true, false, dt) > v);
}

#[test]
fn pause_freezes_clock_and_reload_but_flashes_expire() {
    let mut range = Drill::default();
    range.advance(0.5, true);
    assert!(range.fire());
    assert!(range.strike(0));
    range.reload();
    let before = range.clone();
    range.advance(2., false);
    assert!((range.elapsed - before.elapsed).abs() < f32::EPSILON);
    assert!((range.reload - before.reload).abs() < f32::EPSILON);
    assert!(range.recoil <= 0. && range.hit <= 0.);
    range.advance(1., true);
    assert_eq!(range.ammo, MAGAZINE);
}
