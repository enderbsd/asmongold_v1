use combat::{
    DashState, FLIGHT_BLAST_RADIUS, FLIGHT_BOOST_SPEED, FLIGHT_CHARGE_TIME, FinisherDeck,
    FinisherKind, FlightConfig, FlightInput, FlightPhase, FlightState, JUMP_SPEED, MONSTER_COUNT,
    RipPhase, RipSequence, STEP, SpaceState, TAKEOFF_SPEED, Vec2, Vec3, blitz_knockback,
    movement::{ARRIVAL_RADIUS, replacement},
    radial_knockback, spawn_positions, vertical_speed,
};
use std::time::Duration;

#[test]
fn spawns_spaced_towering_monsters_around_the_start() {
    let spots = spawn_positions(MONSTER_COUNT);
    assert_eq!(spots.len(), usize::from(MONSTER_COUNT));
    assert_eq!(MONSTER_COUNT, 18);
    for (i, pos) in spots.iter().enumerate() {
        assert!(pos.length() >= 8.0, "too close to player start: {pos}");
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
        let mut crossings = [0; 7];
        for frame in 1..=fps * 2 {
            let now = Duration::from_secs_f64(f64::from(frame) / f64::from(fps));
            seq.advance(now.checked_sub(previous).expect("monotonic frames"));
            previous = now;
            for (n, phase) in crossings.iter_mut().zip([
                RipPhase::Struggle,
                RipPhase::Snap,
                RipPhase::Windup,
                RipPhase::Strike,
                RipPhase::Impact,
                RipPhase::Release,
                RipPhase::Complete,
            ]) {
                *n += u8::from(seq.entered(phase));
            }
            assert_eq!(seq.speed() == 0., (260..300).contains(&now.as_millis()));
            assert_eq!(
                seq.phase() == RipPhase::Complete,
                now >= Duration::from_millis(950)
            );
            assert!((0.0..=1.0).contains(&seq.speed()));
        }
        assert_eq!(crossings, [1; 7]);
        assert!((seq.speed() - 1.).abs() < f32::EPSILON);
    }
}

#[test]
fn grip_holds_until_release_and_time_eases_back() {
    let mut seq = RipSequence::default();
    for (dt, phase, speed, grip) in [
        (0, RipPhase::Grab, 1., 0.),
        (100, RipPhase::Struggle, 1., 1.),
        (80, RipPhase::Struggle, 0.625, 1.),
        (80, RipPhase::Snap, 0., 1.),
        (40, RipPhase::Windup, 0.15, 1.),
        (115, RipPhase::Strike, 0.15, 1.),
        (135, RipPhase::Impact, 0.15, 1.),
        (290, RipPhase::Release, 0.15, 1.),
        (55, RipPhase::Release, 0.575, 0.5),
        (55, RipPhase::Complete, 1., 0.),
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
        assert_eq!(seq.entered(RipPhase::Impact), first);
        assert_eq!(seq.entered(RipPhase::Release), first);
        assert_eq!(seq.phase(), RipPhase::Complete);
    }
}

#[test]
fn replacements_arrive_behind_the_player_clear_of_each_other() {
    let mut crowd = spawn_positions(MONSTER_COUNT);
    let player = Vec2::new(500., -300.);
    let first = replacement(player, Vec2::NEG_Y, &crowd).expect("free ring site");
    assert!(first.distance(player + Vec2::Y * ARRIVAL_RADIUS) < 1e-3);
    for i in 0..1000 {
        let spot = replacement(player, Vec2::NEG_Y, &crowd).expect("free ring site");
        assert!((spot.distance(player) - ARRIVAL_RADIUS).abs() < 1e-3);
        assert!(crowd.iter().all(|p| spot.distance(*p) >= 2.4));
        crowd[i % usize::from(MONSTER_COUNT)] = spot;
    }
}

fn flight_input(space: SpaceState, grounded: bool) -> FlightInput {
    FlightInput {
        space,
        boost_held: false,
        grounded,
        move_axes: Vec3::ZERO,
        look_forward: Vec3::NEG_Z,
        look_right: Vec3::X,
    }
}

#[test]
fn space_tap_jumps_cleanly_and_partial_hold_boosts_leap() {
    let mut flight = FlightState::default();
    let tap = flight.step(STEP, flight_input(SpaceState::Tapped, true), 0.);
    assert_eq!(tap.jump_vy, Some(JUMP_SPEED));
    assert!(!tap.charge_started);
    assert!(!tap.takeoff_boom);
    assert!(!flight.blocks_combat());

    let mut held = FlightState::default();
    held.step(STEP, flight_input(SpaceState::JustPressed, true), 0.);
    for _ in 0..35 {
        let t = held.step(STEP, flight_input(SpaceState::Held, true), 0.);
        assert!(!t.takeoff_boom);
    }
    assert!(held.is_charging_committed());
    let release = held.step(STEP, flight_input(SpaceState::Released, true), 0.);
    let leap = release.jump_vy.expect("boosted leap");
    assert!(leap > JUMP_SPEED + 1.5);
}

#[test]
fn neo_charge_launches_into_flight_and_releasing_space_lands_gracefully() {
    let mut flight = FlightState::default();
    let mut started = 0_u8;
    let mut pulses = 0_u8;
    let mut boom = 0_u8;

    let first = flight.step(STEP, flight_input(SpaceState::JustPressed, true), 0.);
    started += u8::from(first.charge_started);
    let mut charged_ticks = 0_u16;
    for _ in 0..90_u16 {
        charged_ticks += 1;
        let tick = flight.step(STEP, flight_input(SpaceState::Held, true), 0.);
        started += u8::from(tick.charge_started);
        pulses += u8::from(tick.charge_pulse);
        boom += u8::from(tick.takeoff_boom);
        if tick.takeoff_boom {
            assert_eq!(tick.override_vel, Some(Vec3::new(0., TAKEOFF_SPEED, 0.)));
            break;
        }
    }
    assert!(f32::from(charged_ticks) * STEP >= FLIGHT_CHARGE_TIME);
    assert_eq!(started, 1);
    assert_eq!(pulses, 2);
    assert_eq!(boom, 1);
    assert!(matches!(flight.phase, FlightPhase::Takeoff { .. }));
    assert!(flight.blocks_combat());

    // Climb out of takeoff into active 3D flight with boost + right strafe bank.
    for _ in 0..30 {
        let mut inp = flight_input(SpaceState::Held, false);
        inp.boost_held = true;
        inp.move_axes = Vec3::new(1., 0., -1.);
        flight.step(STEP, inp, 0.);
    }
    assert!(matches!(
        flight.phase,
        FlightPhase::Flying { boost: true, .. }
    ));
    assert!(flight.bank_angle() < -0.1);
    assert!(flight.velocity.length() > FLIGHT_BOOST_SPEED * 0.5);

    // Releasing space enters falling from flight, then touching down triggers graceful landing.
    flight.step(STEP, flight_input(SpaceState::Released, false), -4.);
    assert!(matches!(
        flight.phase,
        FlightPhase::Falling {
            from_flight: true,
            ..
        }
    ));
    assert!(flight.blocks_combat());
    flight.step(STEP, flight_input(SpaceState::Released, false), -16.5);
    let land = flight.step(STEP, flight_input(SpaceState::Released, true), -16.5);
    assert!(land.landed_impact.is_some_and(|v| v > 15.));
    assert!(matches!(
        flight.phase,
        FlightPhase::Landing { heavy: true, .. }
    ));
    assert!(!flight.blocks_combat());
    for _ in 0..25 {
        flight.step(STEP, flight_input(SpaceState::Released, true), 0.);
    }
    assert_eq!(flight.phase, FlightPhase::Grounded);
}

#[test]
fn flight_knockback_blasts_and_blitzes_monsters_outward() {
    assert!(
        radial_knockback(
            Vec3::ZERO,
            Vec3::new(FLIGHT_BLAST_RADIUS + 1., 0., 0.),
            FLIGHT_BLAST_RADIUS,
            20.,
            10.
        )
        .is_none()
    );
    let (lin, ang) = radial_knockback(
        Vec3::ZERO,
        Vec3::new(3., 0., 0.),
        FLIGHT_BLAST_RADIUS,
        20.,
        10.,
    )
    .expect("inside blast radius");
    assert!(lin.x > 8. && lin.y > 4.);
    assert!(ang.length() > 3.);

    let (blin, bang) = blitz_knockback(
        Vec3::ZERO,
        Vec3::new(0., 0., -24.),
        Vec3::new(0.8, 0., -1.0),
    );
    assert!(blin.z < -12. && blin.x > 4. && blin.y > 5.);
    assert!(bang.length() > 5.);
}

#[test]
fn seeded_deck_exhausts_each_bag_without_repeating_at_the_seam() {
    let mut deck = FinisherDeck::seeded(42);
    let mut replay = FinisherDeck::seeded(42);
    let mut last = None;
    for _ in 0..100 {
        let mut bag = Vec::new();
        for _ in FinisherKind::ALL {
            let kind = deck.draw();
            assert_eq!(kind, replay.draw());
            assert_ne!(last, Some(kind));
            assert!(!bag.contains(&kind));
            bag.push(kind);
            last = Some(kind);
        }
    }
}

#[test]
fn custom_flight_config_overrides_charge_duration_and_takeoff_speed() {
    let mut flight = FlightState::with_config(FlightConfig {
        charge_time: 0.50,
        takeoff_speed: 35.0,
        ..FlightConfig::default()
    });
    flight.step(STEP, flight_input(SpaceState::JustPressed, true), 0.);
    let mut boom = false;
    for _ in 0..35_u16 {
        let tick = flight.step(STEP, flight_input(SpaceState::Held, true), 0.);
        if tick.takeoff_boom {
            assert_eq!(tick.override_vel, Some(Vec3::new(0., 35.0, 0.)));
            boom = true;
            break;
        }
    }
    assert!(boom);
}

#[test]
fn holding_space_alone_keeps_the_takeoff_climb() {
    let mut flight = FlightState::default();
    flight.step(STEP, flight_input(SpaceState::JustPressed, true), 0.);
    while !matches!(flight.phase, FlightPhase::Takeoff { .. }) {
        flight.step(STEP, flight_input(SpaceState::Held, true), 0.);
    }
    let climb = Vec3::new(0., TAKEOFF_SPEED, 0.);
    for _ in 0..600 {
        let tick = flight.step(STEP, flight_input(SpaceState::Held, false), 0.);
        assert_eq!(tick.override_vel, Some(climb));
    }
    assert!(matches!(flight.phase, FlightPhase::Flying { .. }));
}
