use drill::{Drill, Exchange, HEALTH, Impact, REACH, ROUNDS, vertical_speed};

const CLOSE: Exchange = Exchange {
    distance: 1.,
    height: 0.,
    facing: 1.,
    punch: false,
    guard: false,
};

fn step(drill: &mut Drill, input: Exchange, ticks: u16) {
    for _ in 0..ticks {
        drill.advance(1. / 120., input);
    }
}

#[test]
fn a_punch_connects_once_and_only_at_contact() {
    let mut drill = Drill::default();
    assert!(drill.advance(
        0.01,
        Exchange {
            punch: true,
            ..CLOSE
        }
    ));
    assert_eq!(drill.rival, 3);
    step(&mut drill, CLOSE, 50);
    assert_eq!(drill.rival, 2);
    assert!(drill.left);
    step(
        &mut drill,
        Exchange {
            punch: true,
            ..CLOSE
        },
        20,
    );
    assert!(!drill.left);
    assert_eq!(drill.rival, 1);
}

#[test]
fn a_miss_cannot_hit_at_range_behind_or_above() {
    for miss in [
        Exchange {
            distance: REACH + 0.01,
            ..CLOSE
        },
        Exchange {
            facing: -1.,
            ..CLOSE
        },
        Exchange {
            height: 1.,
            ..CLOSE
        },
    ] {
        let mut drill = Drill::default();
        drill.advance(
            0.01,
            Exchange {
                punch: true,
                ..CLOSE
            },
        );
        step(&mut drill, miss, 50);
        assert_eq!(drill.rival, 3);
    }
}

#[test]
fn guard_needs_to_face_the_blow_and_backstepping_dodges_it() {
    for (input, result) in [
        (
            Exchange {
                guard: true,
                punch: true,
                ..CLOSE
            },
            Impact::Blocked,
        ),
        (
            Exchange {
                guard: true,
                facing: -1.,
                ..CLOSE
            },
            Impact::Hurt,
        ),
        (
            Exchange {
                distance: 2.,
                ..CLOSE
            },
            Impact::None,
        ),
    ] {
        let mut drill = Drill::default();
        step(&mut drill, CLOSE, 20);
        assert!(drill.windup() > 0.);
        step(&mut drill, input, 66);
        assert_eq!(drill.last, result);
        assert_eq!(drill.health, HEALTH - u8::from(result == Impact::Hurt));
        assert_eq!(drill.rival, 3);
    }
}

#[test]
fn win_all_rounds_and_keep_the_best_time() {
    let mut drill = Drill::default();
    for round in 1..=ROUNDS {
        assert_eq!(drill.round, round);
        step(
            &mut drill,
            Exchange {
                punch: true,
                ..CLOSE
            },
            500,
        );
        assert_eq!(drill.rival, 0);
        drill.next_round();
    }
    assert!(drill.finished());
    assert_eq!(drill.best, Some(drill.elapsed));
    let best = drill.best;
    drill.restart();
    assert_eq!(drill.best, best);
    assert!(!drill.finished());
}

#[test]
fn defeat_stops_damage_and_the_clock() {
    let mut drill = Drill::default();
    step(&mut drill, CLOSE, 1500);
    assert!(drill.finished());
    assert_eq!(drill.health, 0);
    let elapsed = drill.elapsed;
    step(&mut drill, CLOSE, 120);
    assert!((elapsed - drill.elapsed).abs() < f32::EPSILON);
    assert_eq!(drill.best, None);
}

#[test]
fn no_midair_jump_and_gravity_returns_to_ground() {
    let dt = 1. / 120.;
    let start = vertical_speed(0., true, true, dt);
    let mut v = start;
    for _ in 0..60 {
        v = vertical_speed(v, false, true, dt);
    }
    assert!(v < 0.);
    assert!(vertical_speed(v, true, false, dt) > v);
}
