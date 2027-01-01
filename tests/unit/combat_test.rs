use combat::{
    DashState, EDGE, MONSTER_COUNT, RipPhase, RipSequence, STEP, Vec2, movement::replacement,
    spawn_positions, vertical_speed,
};
use std::time::Duration;

#[test]
fn spawns_spaced_towering_monsters_inside_arena() {
    let spots = spawn_positions(MONSTER_COUNT);
    assert_eq!(spots.len(), usize::from(MONSTER_COUNT));
    assert_eq!(MONSTER_COUNT, 18);
    for (i, pos) in spots.iter().enumerate() {
        assert!(pos.length() >= 8.0, "too close to player start: {pos}");
        assert!(pos.abs().max_element() < EDGE - 3.5, "outside arena: {pos}");
        for other in &spots[..i] {
            assert!(
                pos.distance(*other) >= 3.5,
                "monsters overlap: {pos} vs {other}"
            );
        }
    }
}

#[test]
fn jump_needs_ground_and_dash_enforces_cooldown() {
    let up = vertical_speed(0., true, true, STEP);
    assert!(up > 0.);
    assert!(vertical_speed(up, false, true, STEP) < up);

    let mut dash = DashState::default();
    assert!(dash.trigger(Vec2::NEG_Y));
    assert!(!dash.trigger(Vec2::NEG_Y));
    assert!(dash.active());
    let first_v = dash.step(STEP);
    assert!(first_v.y < -5.);
    for _ in 0..45_u16 {
        dash.step(STEP);
    }
    assert!(!dash.active());
    assert!(dash.trigger(Vec2::X));
}

#[test]
fn rip_has_a_single_freeze_and_recovers_at_every_frame_rate() {
    for fps in [30, 60, 144] {
        let mut seq = RipSequence::default();
        let mut previous = Duration::ZERO;
        let mut crossings = [0; 5];
        for frame in 1..=fps * 2 {
            let now = Duration::from_secs_f64(f64::from(frame) / f64::from(fps));
            seq.advance(now.checked_sub(previous).expect("monotonic frames"));
            previous = now;
            for (n, phase) in crossings.iter_mut().zip([
                RipPhase::Struggle,
                RipPhase::Snap,
                RipPhase::Flight,
                RipPhase::Release,
                RipPhase::Complete,
            ]) {
                *n += u8::from(seq.entered(phase));
            }
            assert_eq!(seq.speed() == 0., (600..670).contains(&now.as_millis()));
            assert_eq!(
                seq.phase() == RipPhase::Complete,
                now >= Duration::from_millis(1300)
            );
            assert!((0.0..=1.0).contains(&seq.speed()));
        }
        assert_eq!(crossings, [1; 5]);
        assert!((seq.speed() - 1.).abs() < f32::EPSILON);
    }
}

#[test]
fn grip_holds_until_release_and_time_eases_back() {
    let mut seq = RipSequence::default();
    for (dt, phase, speed, grip) in [
        (0, RipPhase::Grab, 1., 0.),
        (180, RipPhase::Struggle, 1., 1.),
        (210, RipPhase::Struggle, 0.625, 1.),
        (210, RipPhase::Snap, 0., 1.),
        (70, RipPhase::Flight, 0.18, 1.),
        (390, RipPhase::Release, 0.18, 1.),
        (120, RipPhase::Release, 0.59, 0.5),
        (120, RipPhase::Complete, 1., 0.),
    ] {
        seq.advance(Duration::from_millis(dt));
        assert_eq!(seq.phase(), phase);
        assert!((seq.speed() - speed).abs() < 1e-5);
        assert!((seq.grip() - grip).abs() < 1e-5);
    }
}

#[test]
fn a_long_frame_cannot_skip_or_repeat_the_snap_or_release() {
    let mut seq = RipSequence::default();
    for first in [true, false] {
        seq.advance(Duration::from_secs(2));
        assert_eq!(seq.entered(RipPhase::Snap), first);
        assert_eq!(seq.entered(RipPhase::Release), first);
        assert_eq!(seq.phase(), RipPhase::Complete);
    }
}

#[test]
fn replacements_keep_clear_of_the_player_and_each_other() {
    let mut crowd = spawn_positions(MONSTER_COUNT);
    let player = Vec2::new(0., 2.);
    for i in 0..1000 {
        let spot = replacement(player, Vec2::NEG_Y, &crowd).expect("free perimeter site");
        assert!(spot.y > player.y);
        assert!(spot.distance(player) >= 8.);
        assert!(spot.abs().max_element() < EDGE);
        assert!(crowd.iter().all(|p| spot.distance(*p) >= 2.4));
        crowd[i % usize::from(MONSTER_COUNT)] = spot;
    }
}
