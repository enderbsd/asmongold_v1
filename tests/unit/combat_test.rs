use combat::{
    ComboState, DashState, EDGE, HIT_MIN_SPEED, HitCounter, MONSTER_COUNT, Quat, RipPhase,
    SLAM_RADIUS, STEP, SwingKind, Vec3, impact_impulse, pd_track_velocity, radial_blast_impulse,
    rip_phase, rip_time_scale, spawn_positions, swing_pose, vertical_speed,
};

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
fn three_beat_combo_cycles_buffers_and_triggers_overhead_slam() {
    let mut combo = ComboState::default();
    let first = combo.step(STEP, true, true, false);
    assert_eq!(first.started, Some(SwingKind::Forehand));
    assert!(!first.slam_impact);

    // Buffer a press late in Beat 1 (Forehand is 0.56s ≈ 34 ticks).
    let mut started_second = None;
    for tick in 0..50_u16 {
        let press = tick == 20;
        let res = combo.step(STEP, true, press, false);
        if let Some(kind) = res.started {
            started_second = Some(kind);
            break;
        }
    }
    assert_eq!(started_second, Some(SwingKind::Backhand));

    // Hold LMB into Beat 3 (Overhead) and confirm slam_impact fires exactly once.
    let mut started_third = None;
    let mut slam_count = 0_u8;
    for _ in 0..100_u16 {
        let res = combo.step(STEP, true, false, true);
        if res.started == Some(SwingKind::Overhead) {
            started_third = res.started;
        }
        if res.slam_impact {
            slam_count += 1;
            break;
        }
    }
    assert_eq!(started_third, Some(SwingKind::Overhead));
    assert_eq!(slam_count, 1);
}

#[test]
fn empty_handed_triggers_shove_and_active_windows_are_bounded() {
    let mut combo = ComboState::default();
    let tick = combo.step(STEP, false, true, false);
    assert_eq!(tick.started, Some(SwingKind::Shove));

    for kind in [
        SwingKind::Forehand,
        SwingKind::Backhand,
        SwingKind::Overhead,
        SwingKind::Shove,
    ] {
        let start = swing_pose(kind, 0.0);
        let mid = swing_pose(kind, 0.5);
        let end = swing_pose(kind, 1.0);
        assert!(!start.active);
        assert!(mid.active);
        assert!(!end.active);
        assert!(mid.grip_offset.is_finite());
        assert!(mid.grip_rotation.is_finite());
    }
}

#[test]
fn rip_phases_and_slow_motion_curve_progress_cleanly() {
    assert_eq!(rip_phase(0.05).0, RipPhase::Clamp);
    assert_eq!(rip_phase(0.55).0, RipPhase::Tug);
    assert_eq!(rip_phase(0.92).0, RipPhase::Snap);

    assert!((rip_time_scale(0.1) - 1.0).abs() < 1e-4);
    assert!(rip_time_scale(0.75) < 0.72);
    assert!((rip_time_scale(1.0) - 1.0).abs() < 1e-4);
}

#[test]
fn hit_counter_escalates_ranks_and_decays_cleanly() {
    let mut counter = HitCounter::default();
    assert_eq!(counter.rank(), "");
    counter.register(3);
    assert_eq!(counter.rank(), "SAVAGE!");
    counter.register(4);
    assert_eq!(counter.rank(), "BRUTAL!");
    counter.register(6);
    assert_eq!(counter.rank(), "CARNAGE!");
    counter.register(8);
    assert_eq!(counter.rank(), "GODLIKE!");

    for _ in 0..260_u16 {
        counter.step(STEP);
    }
    assert_eq!(counter.hits, 0);
    assert_eq!(counter.rank(), "");
}

#[test]
fn pd_controller_converges_and_handles_edge_rotations() {
    let (lin, ang) = pd_track_velocity(
        Vec3::ZERO,
        Quat::IDENTITY,
        Vec3::new(10., 0., 0.),
        Quat::from_rotation_y(std::f32::consts::PI),
        Vec3::ZERO,
    );
    assert!(lin.x > 0. && lin.length() <= 38.01);
    assert!(ang.is_finite() && ang.length() <= 28.01);

    let (lin0, ang0) = pd_track_velocity(
        Vec3::ONE,
        Quat::IDENTITY,
        Vec3::ONE,
        Quat::IDENTITY,
        Vec3::ZERO,
    );
    assert_eq!(lin0, Vec3::ZERO);
    assert_eq!(ang0, Vec3::ZERO);
}

#[test]
fn impact_and_radial_blast_impulses_scale_and_bound_cleanly() {
    assert!(
        impact_impulse(
            Vec3::new(0., 0., -(HIT_MIN_SPEED - 0.5)),
            Vec3::NEG_Z,
            false
        )
        .is_none()
    );

    let medium = impact_impulse(Vec3::new(0., 0., -10.), Vec3::NEG_Z, false).unwrap();
    let heavy = impact_impulse(Vec3::new(0., 0., -24.), Vec3::NEG_Z, false).unwrap();
    let thrown = impact_impulse(Vec3::new(0., 0., -24.), Vec3::NEG_Z, true).unwrap();

    assert!(heavy.impulse.length() > medium.impulse.length());
    assert!(thrown.impulse.length() > heavy.impulse.length());
    assert!(heavy.impulse.y > 0.);
    assert!(heavy.hitstop >= medium.hitstop);

    let close =
        radial_blast_impulse(Vec3::ZERO, Vec3::new(1.5, 0., 0.), SLAM_RADIUS, 16., 10.).unwrap();
    let edge =
        radial_blast_impulse(Vec3::ZERO, Vec3::new(5.0, 0., 0.), SLAM_RADIUS, 16., 10.).unwrap();
    let far = radial_blast_impulse(Vec3::ZERO, Vec3::new(7.0, 0., 0.), SLAM_RADIUS, 16., 10.);
    assert!(close.0.length() > edge.0.length());
    assert!(close.0.y > 0. && close.1.length() > 0.);
    assert!(far.is_none());
}

#[test]
fn jump_needs_ground_and_dash_enforces_cooldown() {
    let up = vertical_speed(0., true, true, STEP);
    assert!(up > 0.);
    assert!(vertical_speed(up, false, true, STEP) < up);

    let mut dash = DashState::default();
    assert!(dash.trigger(combat::Vec2::NEG_Y));
    assert!(!dash.trigger(combat::Vec2::NEG_Y));
    assert!(dash.active());
    let first_v = dash.step(STEP);
    assert!(first_v.y < -5.);
    for _ in 0..45_u16 {
        dash.step(STEP);
    }
    assert!(!dash.active());
    assert!(dash.trigger(combat::Vec2::X));
}
