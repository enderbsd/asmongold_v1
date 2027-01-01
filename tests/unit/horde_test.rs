use horde::{COUNT, EDGE, Horde, LAUNCH, STEP, Vec2, vertical_speed};

#[test]
fn starts_with_a_thousand_distinct_live_monsters() {
    let h = Horde::default();
    assert_eq!(h.remaining, 1000);
    assert_eq!(h.monsters.len(), 1000);
    for (index, m) in h.monsters.iter().enumerate() {
        assert!(m.position.length() < EDGE && m.position.length() > 2.);
        assert!(m.down <= 0.);
        assert!(
            h.monsters[..index]
                .iter()
                .all(|other| m.position.distance_squared(other.position) > 1.)
        );
    }
}

#[test]
fn punch_sweeps_the_front_once_at_contact() {
    let mut h = Horde::default();
    h.monsters[0].position = Vec2::new(-0.7, -1.4);
    h.monsters[1].position = Vec2::new(0.7, -1.4);
    h.monsters[2].position = Vec2::new(0., 1.35);
    let first = h.step(Vec2::ZERO, Vec2::NEG_Y, 0., true);
    assert!(first.started);
    assert_eq!(first.hits, 0);
    for _ in 0..75 {
        h.step(Vec2::ZERO, Vec2::NEG_Y, 0., false);
    }
    assert_eq!(h.remaining, 998);
    assert!(h.monsters[0].down >= LAUNCH && h.monsters[1].down >= LAUNCH);
    assert!(h.monsters[2].down <= 0.);
}

#[test]
fn misses_at_distance_or_above_and_alternates_when_held() {
    let mut h = Horde::default();
    h.monsters[0].position = Vec2::new(0., -1.2);
    let mut starts = 0;
    for _ in 0..60 {
        let strike = h.step(Vec2::ZERO, Vec2::NEG_Y, 1., true);
        starts += u8::from(strike.started);
    }
    assert_eq!(starts, 2);
    assert!(!h.left);
    assert_eq!(h.remaining, usize::from(COUNT));
    let mut far = Horde::default();
    for _ in 0..18 {
        far.step(Vec2::ZERO, Vec2::NEG_Y, 0., true);
    }
    assert_eq!(far.remaining, 1000);
}

#[test]
fn crowd_stays_on_the_field_and_punched_monsters_never_return() {
    let mut h = Horde::default();
    for index in 0..1400_u16 {
        let forward = Vec2::from_angle(f32::from(index) * 0.022);
        h.step(Vec2::ZERO, forward, 0., true);
    }
    assert!(h.remaining < 1000);
    let left = h.remaining;
    for _ in 0..180 {
        h.step(Vec2::splat(EDGE - 0.4), Vec2::X, 0., false);
    }
    assert_eq!(h.remaining, left);
    assert_eq!(left, h.monsters.iter().filter(|m| m.down <= 0.).count());
    assert!(
        h.monsters
            .iter()
            .all(|m| m.position.abs().max_element() < EDGE)
    );
}

#[test]
fn jump_needs_ground_contact() {
    let up = vertical_speed(0., true, true, STEP);
    assert!(up > 0.);
    assert!(vertical_speed(up, false, true, STEP) < up);
}

#[test]
fn can_clear_the_entire_field_without_respawns() {
    let mut h = Horde::default();
    let mut total = 0;
    for tick in 0..24_000_u16 {
        let forward = Vec2::from_angle(f32::from(tick) * 0.017);
        total += h.step(Vec2::ZERO, forward, 0., true).hits;
        if h.remaining == 0 {
            break;
        }
    }
    assert_eq!(total, 1000);
    for _ in 0..120 {
        h.step(Vec2::ZERO, Vec2::NEG_Y, 0., true);
    }
    assert!(h.monsters.iter().all(|m| m.down >= LAUNCH));
    assert_eq!(h.remaining, 0);
}
