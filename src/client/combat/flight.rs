//! Pure deterministic Neo-style ground crouch charge, sonic-boom takeoff, 3D flight, and graceful landing.

use crate::smoothstep;
use bevy_math::Vec3;

pub const FLIGHT_CHARGE_TIME: f32 = 1.25;
pub const TAP_JUMP_WINDOW: f32 = 0.18;
pub const TAKEOFF_DURATION: f32 = 0.30;
pub const TAKEOFF_SPEED: f32 = 26.0;
pub const FLIGHT_CRUISE_SPEED: f32 = 16.5;
pub const FLIGHT_BOOST_SPEED: f32 = 29.0;
pub const FLIGHT_ALTITUDE_MAX: f32 = 46.0;
pub const FLIGHT_BLAST_RADIUS: f32 = 7.2;
pub const LANDING_DURATION: f32 = 0.28;
pub const JUMP_SPEED: f32 = 7.2;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SpaceState {
    #[default]
    Released,
    Tapped,
    JustPressed,
    Held,
}

impl SpaceState {
    #[must_use]
    pub const fn pressed(self) -> bool {
        matches!(self, Self::Tapped | Self::JustPressed)
    }

    #[must_use]
    pub const fn held(self) -> bool {
        matches!(self, Self::JustPressed | Self::Held)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum FlightPhase {
    #[default]
    Grounded,
    Charging {
        elapsed: f32,
        pulses: u8,
    },
    Takeoff {
        timer: f32,
    },
    Flying {
        boost: bool,
        bank: f32,
    },
    Falling {
        peak_fall_speed: f32,
        from_flight: bool,
    },
    Landing {
        timer: f32,
        heavy: bool,
    },
}

#[derive(Clone, Copy, Debug, Default)]
pub struct FlightInput {
    pub space: SpaceState,
    pub boost_held: bool,
    pub grounded: bool,
    pub altitude: f32,
    pub move_axes: Vec3,
    pub look_forward: Vec3,
    pub look_right: Vec3,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct FlightTick {
    pub override_vel: Option<Vec3>,
    pub jump_vy: Option<f32>,
    pub charge_started: bool,
    pub charge_pulse: bool,
    pub takeoff_boom: bool,
    pub landed_impact: Option<f32>,
}

#[derive(Clone, Debug, Default)]
pub struct FlightState {
    pub phase: FlightPhase,
    pub velocity: Vec3,
}

impl FlightState {
    /// Raw charge ratio `0..=1` across the full `FLIGHT_CHARGE_TIME`.
    #[must_use]
    pub fn charge_progress(&self) -> f32 {
        match self.phase {
            FlightPhase::Charging { elapsed, .. } => (elapsed / FLIGHT_CHARGE_TIME).clamp(0., 1.),
            _ => 0.,
        }
    }

    /// Smooth `0..=1` crouch intensity that stays `0` during a quick tap jump and ramps in past `TAP_JUMP_WINDOW`.
    #[must_use]
    pub fn crouch_weight(&self) -> f32 {
        match self.phase {
            FlightPhase::Charging { elapsed, .. } => smoothstep(0.10, 0.34, elapsed),
            _ => 0.,
        }
    }

    /// Smooth `0..=1` landing cushion intensity during graceful touchdown recovery.
    #[must_use]
    pub fn landing_weight(&self) -> f32 {
        match self.phase {
            FlightPhase::Landing { timer, heavy } => {
                let u = (timer / LANDING_DURATION).clamp(0., 1.);
                let scale = if heavy { 1.0 } else { 0.65 };
                (u * std::f32::consts::PI).sin() * scale
            }
            _ => 0.,
        }
    }

    #[must_use]
    pub const fn is_charging_committed(&self) -> bool {
        match self.phase {
            FlightPhase::Charging { elapsed, .. } => elapsed >= TAP_JUMP_WINDOW,
            _ => false,
        }
    }

    #[must_use]
    pub const fn is_flying(&self) -> bool {
        matches!(
            self.phase,
            FlightPhase::Takeoff { .. } | FlightPhase::Flying { .. }
        )
    }

    #[must_use]
    pub const fn is_boosted(&self) -> bool {
        matches!(self.phase, FlightPhase::Flying { boost: true, .. })
    }

    #[must_use]
    pub const fn blocks_combat(&self) -> bool {
        matches!(
            self.phase,
            FlightPhase::Takeoff { .. }
                | FlightPhase::Flying { .. }
                | FlightPhase::Falling {
                    from_flight: true,
                    ..
                }
        ) || self.is_charging_committed()
    }

    #[must_use]
    pub const fn bank_angle(&self) -> f32 {
        match self.phase {
            FlightPhase::Flying { bank, .. } => bank,
            _ => 0.,
        }
    }

    pub fn cancel(&mut self) {
        self.phase = FlightPhase::Grounded;
        self.velocity = Vec3::ZERO;
    }

    fn begin_from_ground(&mut self, space: SpaceState, tick: &mut FlightTick) {
        match space {
            SpaceState::Tapped => {
                self.phase = FlightPhase::Falling {
                    peak_fall_speed: 0.,
                    from_flight: false,
                };
                tick.jump_vy = Some(JUMP_SPEED);
            }
            SpaceState::JustPressed => {
                self.phase = FlightPhase::Charging {
                    elapsed: 0.,
                    pulses: 0,
                };
            }
            SpaceState::Released | SpaceState::Held => {}
        }
    }

    fn step_charging(
        &mut self,
        dt: f32,
        input: FlightInput,
        mut elapsed: f32,
        mut pulses: u8,
        tick: &mut FlightTick,
    ) {
        if !input.grounded {
            self.phase = FlightPhase::Falling {
                peak_fall_speed: 0.,
                from_flight: false,
            };
            return;
        }
        if !input.space.held() {
            let vy = if elapsed < TAP_JUMP_WINDOW {
                JUMP_SPEED
            } else {
                let u = smoothstep(TAP_JUMP_WINDOW, FLIGHT_CHARGE_TIME, elapsed);
                JUMP_SPEED + 6.8 * u
            };
            self.phase = FlightPhase::Falling {
                peak_fall_speed: 0.,
                from_flight: false,
            };
            tick.jump_vy = Some(vy);
            return;
        }
        let was_committed = elapsed >= TAP_JUMP_WINDOW;
        elapsed += dt;
        if !was_committed && elapsed >= TAP_JUMP_WINDOW {
            tick.charge_started = true;
        }
        let next_pulse = if elapsed >= FLIGHT_CHARGE_TIME * 0.76 {
            2
        } else {
            u8::from(elapsed >= FLIGHT_CHARGE_TIME * 0.44)
        };
        if next_pulse > pulses {
            pulses = next_pulse;
            tick.charge_pulse = true;
        }
        if elapsed >= FLIGHT_CHARGE_TIME {
            self.phase = FlightPhase::Takeoff {
                timer: TAKEOFF_DURATION,
            };
            self.velocity = Vec3::new(0., TAKEOFF_SPEED, 0.);
            tick.takeoff_boom = true;
            tick.override_vel = Some(self.velocity);
        } else {
            self.phase = FlightPhase::Charging { elapsed, pulses };
            if elapsed >= TAP_JUMP_WINDOW {
                tick.override_vel = Some(Vec3::new(0., -1., 0.));
            }
        }
    }

    fn step_takeoff(&mut self, dt: f32, input: FlightInput, mut timer: f32, tick: &mut FlightTick) {
        timer -= dt;
        let u = 1. - (timer / TAKEOFF_DURATION).clamp(0., 1.);
        let climb = TAKEOFF_SPEED * (1. - 0.55 * u);
        let steer = input.look_forward.with_y(0.).normalize_or_zero() * (-input.move_axes.z * 6.0)
            + input.look_right.with_y(0.).normalize_or_zero() * (input.move_axes.x * 5.0);
        self.velocity = Vec3::new(steer.x, climb, steer.z);
        if input.altitude >= FLIGHT_ALTITUDE_MAX && self.velocity.y > 0. {
            self.velocity.y = 0.;
        }
        tick.override_vel = Some(self.velocity);
        if !input.space.held() {
            self.phase = FlightPhase::Falling {
                peak_fall_speed: 0.,
                from_flight: true,
            };
        } else if timer <= 0. {
            self.phase = FlightPhase::Flying {
                boost: input.boost_held,
                bank: 0.,
            };
        } else {
            self.phase = FlightPhase::Takeoff { timer };
        }
    }

    fn step_flying(&mut self, dt: f32, input: FlightInput, mut bank: f32, tick: &mut FlightTick) {
        if !input.space.held() {
            self.phase = FlightPhase::Falling {
                peak_fall_speed: (-self.velocity.y).max(0.),
                from_flight: true,
            };
            return;
        }
        let forward = input.look_forward.try_normalize().unwrap_or(Vec3::NEG_Z);
        let right = input.look_right.try_normalize().unwrap_or(Vec3::X);
        let raw_dir = forward * -input.move_axes.z + right * input.move_axes.x;
        let max_speed = if input.boost_held {
            FLIGHT_BOOST_SPEED
        } else {
            FLIGHT_CRUISE_SPEED
        };
        let mut target = raw_dir.normalize_or_zero() * max_speed;
        if raw_dir.length_squared() < 0.01 && input.altitude < 2.2 {
            target.y = 2.4;
        }
        if input.altitude >= FLIGHT_ALTITUDE_MAX && target.y > 0. {
            target.y = 0.;
        }
        let accel = if input.boost_held { 34. } else { 24. };
        self.velocity = self.velocity.move_towards(target, accel * dt);
        let target_bank = (-input.move_axes.x * 0.45).clamp(-0.5, 0.5);
        bank += (target_bank - bank) * (8.5 * dt).min(1.);
        self.phase = FlightPhase::Flying {
            boost: input.boost_held,
            bank,
        };
        tick.override_vel = Some(self.velocity);
    }

    fn step_falling(
        &mut self,
        input: FlightInput,
        current_vy: f32,
        mut peak_fall_speed: f32,
        from_flight: bool,
        tick: &mut FlightTick,
    ) {
        peak_fall_speed = peak_fall_speed.max(-current_vy);
        if input.grounded {
            if from_flight || peak_fall_speed > 10.5 {
                let heavy = peak_fall_speed > 13.5;
                self.phase = FlightPhase::Landing {
                    timer: LANDING_DURATION,
                    heavy,
                };
                self.velocity = Vec3::ZERO;
                tick.landed_impact = Some(peak_fall_speed);
            } else {
                self.phase = FlightPhase::Grounded;
                self.velocity = Vec3::ZERO;
            }
        } else {
            self.phase = FlightPhase::Falling {
                peak_fall_speed,
                from_flight,
            };
        }
    }

    pub fn step(&mut self, dt: f32, input: FlightInput, current_vy: f32) -> FlightTick {
        let mut tick = FlightTick::default();
        match self.phase {
            FlightPhase::Grounded => {
                if input.grounded {
                    self.begin_from_ground(input.space, &mut tick);
                } else {
                    self.phase = FlightPhase::Falling {
                        peak_fall_speed: (-current_vy).max(0.),
                        from_flight: false,
                    };
                }
            }
            FlightPhase::Charging { elapsed, pulses } => {
                self.step_charging(dt, input, elapsed, pulses, &mut tick);
            }
            FlightPhase::Takeoff { timer } => {
                self.step_takeoff(dt, input, timer, &mut tick);
            }
            FlightPhase::Flying { bank, .. } => {
                self.step_flying(dt, input, bank, &mut tick);
            }
            FlightPhase::Falling {
                peak_fall_speed,
                from_flight,
            } => {
                self.step_falling(input, current_vy, peak_fall_speed, from_flight, &mut tick);
            }
            FlightPhase::Landing { mut timer, heavy } => {
                timer -= dt;
                if !input.grounded {
                    self.phase = FlightPhase::Falling {
                        peak_fall_speed: 0.,
                        from_flight: false,
                    };
                } else if timer <= 0. || input.space.pressed() {
                    self.phase = FlightPhase::Grounded;
                    self.begin_from_ground(input.space, &mut tick);
                } else {
                    self.phase = FlightPhase::Landing { timer, heavy };
                }
            }
        }
        tick
    }
}

/// Radial blast `(linear_vel, angular_vel)` for sonic-boom takeoff and heavy superhero landings.
#[must_use]
pub fn radial_knockback(
    origin: Vec3,
    target: Vec3,
    radius: f32,
    force: f32,
    lift: f32,
) -> Option<(Vec3, Vec3)> {
    let delta = (target - origin).with_y(0.);
    let dist = delta.length();
    if dist > radius {
        return None;
    }
    let falloff = (1. - dist / radius).clamp(0.25, 1.);
    let dir = delta.try_normalize().unwrap_or(Vec3::Z);
    let linear = dir * (force * falloff) + Vec3::Y * (lift * falloff);
    let angular = Vec3::Y.cross(dir) * (9.5 * falloff) + Vec3::Y * (3.2 * falloff);
    Some((linear, angular))
}

/// Directional blitz `(linear_vel, angular_vel)` when the flying hero plows into a monster.
#[must_use]
pub fn blitz_knockback(hero_pos: Vec3, hero_vel: Vec3, target_pos: Vec3) -> (Vec3, Vec3) {
    let speed = hero_vel.length().max(12.);
    let forward = hero_vel.try_normalize().unwrap_or(Vec3::NEG_Z);
    let side = (target_pos - hero_pos).with_y(0.).normalize_or_zero();
    let dir = (forward * 0.72 + side * 0.55).normalize_or_zero();
    let linear = dir * (speed * 0.85 + 8.0) + Vec3::Y * 7.5;
    let angular = Vec3::Y.cross(dir) * 11.0 + Vec3::Y * 4.5;
    (linear, angular)
}
