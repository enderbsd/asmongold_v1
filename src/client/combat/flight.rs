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

#[derive(Clone, Copy, Debug)]
pub struct FlightConfig {
    pub charge_time: f32,
    pub tap_jump_window: f32,
    pub takeoff_duration: f32,
    pub takeoff_speed: f32,
    pub cruise_speed: f32,
    pub boost_speed: f32,
    pub altitude_max: f32,
    pub blast_radius: f32,
    pub landing_duration: f32,
    pub jump_speed: f32,
}

impl Default for FlightConfig {
    fn default() -> Self {
        Self {
            charge_time: FLIGHT_CHARGE_TIME,
            tap_jump_window: TAP_JUMP_WINDOW,
            takeoff_duration: TAKEOFF_DURATION,
            takeoff_speed: TAKEOFF_SPEED,
            cruise_speed: FLIGHT_CRUISE_SPEED,
            boost_speed: FLIGHT_BOOST_SPEED,
            altitude_max: FLIGHT_ALTITUDE_MAX,
            blast_radius: FLIGHT_BLAST_RADIUS,
            landing_duration: LANDING_DURATION,
            jump_speed: JUMP_SPEED,
        }
    }
}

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
    pub config: FlightConfig,
}

impl FlightState {
    #[must_use]
    pub const fn with_config(config: FlightConfig) -> Self {
        Self {
            phase: FlightPhase::Grounded,
            velocity: Vec3::ZERO,
            config,
        }
    }

    /// Raw charge ratio `0..=1` across the full `config.charge_time`.
    #[must_use]
    pub fn charge_progress(&self) -> f32 {
        match self.phase {
            FlightPhase::Charging { elapsed, .. } => {
                (elapsed / self.config.charge_time).clamp(0., 1.)
            }
            _ => 0.,
        }
    }

    /// Smooth `0..=1` crouch intensity that stays `0` during a quick tap jump and ramps in past `tap_jump_window`.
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
                let u = (timer / self.config.landing_duration).clamp(0., 1.);
                let scale = if heavy { 1.0 } else { 0.65 };
                (u * std::f32::consts::PI).sin() * scale
            }
            _ => 0.,
        }
    }

    #[must_use]
    pub const fn is_charging_committed(&self) -> bool {
        match self.phase {
            FlightPhase::Charging { elapsed, .. } => elapsed >= self.config.tap_jump_window,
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
                tick.jump_vy = Some(self.config.jump_speed);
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
        let cfg = self.config;
        if !input.grounded {
            self.phase = FlightPhase::Falling {
                peak_fall_speed: 0.,
                from_flight: false,
            };
            return;
        }
        if !input.space.held() {
            let vy = if elapsed < cfg.tap_jump_window {
                cfg.jump_speed
            } else {
                let u = smoothstep(cfg.tap_jump_window, cfg.charge_time, elapsed);
                cfg.jump_speed + 6.8 * u
            };
            self.phase = FlightPhase::Falling {
                peak_fall_speed: 0.,
                from_flight: false,
            };
            tick.jump_vy = Some(vy);
            return;
        }
        let was_committed = elapsed >= cfg.tap_jump_window;
        elapsed += dt;
        if !was_committed && elapsed >= cfg.tap_jump_window {
            tick.charge_started = true;
        }
        let next_pulse = if elapsed >= cfg.charge_time * 0.76 {
            2
        } else {
            u8::from(elapsed >= cfg.charge_time * 0.44)
        };
        if next_pulse > pulses {
            pulses = next_pulse;
            tick.charge_pulse = true;
        }
        if elapsed >= cfg.charge_time {
            self.phase = FlightPhase::Takeoff {
                timer: cfg.takeoff_duration,
            };
            self.velocity = Vec3::new(0., cfg.takeoff_speed, 0.);
            tick.takeoff_boom = true;
            tick.override_vel = Some(self.velocity);
        } else {
            self.phase = FlightPhase::Charging { elapsed, pulses };
            if elapsed >= cfg.tap_jump_window {
                tick.override_vel = Some(Vec3::new(0., -1., 0.));
            }
        }
    }

    fn step_takeoff(&mut self, dt: f32, input: FlightInput, mut timer: f32, tick: &mut FlightTick) {
        let cfg = self.config;
        timer -= dt;
        let u = 1. - (timer / cfg.takeoff_duration).clamp(0., 1.);
        let climb = cfg.takeoff_speed * (1. - 0.55 * u);
        let steer = input.look_forward.with_y(0.).normalize_or_zero() * (-input.move_axes.z * 6.0)
            + input.look_right.with_y(0.).normalize_or_zero() * (input.move_axes.x * 5.0);
        self.velocity = Vec3::new(steer.x, climb, steer.z);
        if input.altitude >= cfg.altitude_max && self.velocity.y > 0. {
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
        let cfg = self.config;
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
            cfg.boost_speed
        } else {
            cfg.cruise_speed
        };
        let mut target = raw_dir.normalize_or_zero() * max_speed;
        if raw_dir.length_squared() < 0.01 && input.altitude < 2.2 {
            target.y = 2.4;
        }
        if input.altitude >= cfg.altitude_max && target.y > 0. {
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
                    timer: self.config.landing_duration,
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
