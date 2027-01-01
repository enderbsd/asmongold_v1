use combat::{
    ComboState, DashState, EDGE, HIT_MIN_SPEED, MONSTER_COUNT, Quat, STEP, SwingKind, Vec3,
    impact_impulse, pd_track_velocity, spawn_positions, swing_pose, vertical_speed,
};

#[test]
fn spawns_spaced_large_monsters_inside_arena() {
    let spots = spawn_positions(MONSTER_COUNT);
    assert_eq!(spots.len(), usize::from(MONSTER_COUNT));
    for (i, pos) in spots.iter().enumerate() {
        assert!(pos.length() >= 7.5, "too close to player start: {pos}");
        assert!(pos.abs().max_element() < EDGE - 3.0, "outside arena: {pos}");
        for other in &spots[..i] {
            assert!(
                pos.distance(*other) >= 3.0,
                "monsters overlap: {pos} vs {other}"
            );
        }
    }
}

#[test]
fn three_beat_combo_cycles_and_buffers_inputs() {
    let mut combo = ComboState::default();
    let first = combo.step(STEP, true, true, false);
    assert_eq!(first.started, Some(SwingKind::Forehand));

    // Buffer a second press late in the first swing.
    let mut started_second = None;
    for tick in 0..40_u16 {
        let press = tick == 14;
        let res = combo.step(STEP, true, press, false);
        if let Some(kind) = res.started {
            started_second = Some(kind);
            break;
        }
    }
    assert_eq!(started_second, Some(SwingKind::Backhand));

    // Hold LMB to automatically chain into Overhead.
    let mut started_third = None;
    for _ in 0..40_u16 {
        let res = combo.step(STEP, true, false, true);
        if let Some(kind) = res.started {
            started_third = Some(kind);
            break;
        }
    }
    assert_eq!(started_third, Some(SwingKind::Overhead));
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
fn pd_controller_converges_and_handles_edge_rotations() {
    let (lin, ang) = pd_track_velocity(
        Vec3::ZERO,
        Quat::IDENTITY,
        Vec3::new(10., 0., 0.),
        Quat::from_rotation_y(std::f32::consts::PI),
        Vec3::ZERO,
    );
    assert!(lin.x > 0. && lin.length() <= 36.01);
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
fn impact_impulse_ignores_light_grazes_and_scales_with_speed() {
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
