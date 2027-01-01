//! Sparring rules. The caller supplies relative positions at each physics step.
pub const ROUNDS: u8 = 3;
pub const HEALTH: u8 = 6;
pub const REACH: f32 = 1.42;
const PUNCH: f32 = 0.43;
const CONTACT: f32 = 0.14;
const FLASH: f32 = 0.19;
const RECOVERY: f32 = 0.78;

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Impact {
    #[default]
    None,
    Landed,
    Blocked,
    Hurt,
}

#[derive(Debug, Clone, Copy)]
pub struct Exchange {
    pub distance: f32,
    pub height: f32,
    pub facing: f32,
    pub punch: bool,
    pub guard: bool,
}

#[derive(Debug)]
pub struct Drill {
    pub round: u8,
    pub health: u8,
    pub rival: u8,
    pub elapsed: f32,
    pub best: Option<f32>,
    pub guarded: bool,
    pub last: Impact,
    pub flash: f32,
    pub left: bool,
    pub rest: f32,
    punch: f32,
    attack: f32,
}

impl Default for Drill {
    fn default() -> Self {
        Self {
            round: 1,
            health: HEALTH,
            rival: 3,
            elapsed: 0.,
            best: None,
            guarded: false,
            last: Impact::None,
            flash: 0.,
            left: false,
            rest: 0.,
            punch: 0.,
            attack: 0.,
        }
    }
}

impl Drill {
    #[must_use]
    pub fn finished(&self) -> bool {
        self.health == 0 || (self.round == ROUNDS && self.rival == 0)
    }

    pub fn restart(&mut self) {
        *self = Self {
            best: self.best,
            ..Self::default()
        };
    }

    pub fn next_round(&mut self) {
        if self.rival == 0 && !self.finished() && self.rest <= 0. {
            self.round += 1;
            self.rival = self.round + 2;
            self.health = (self.health + 1).min(HEALTH);
            self.attack = 0.;
            self.punch = 0.;
            self.guarded = false;
        }
    }

    #[must_use]
    pub fn windup(&self) -> f32 {
        ((self.attack - RECOVERY) / self.warning()).clamp(0., 1.)
    }

    fn warning(&self) -> f32 {
        0.76 - 0.10 * f32::from(self.round)
    }

    #[must_use]
    pub fn extension(&self) -> f32 {
        ((PUNCH - self.punch) / CONTACT)
            .min(self.punch / (PUNCH - CONTACT))
            .clamp(0., 1.)
    }

    #[must_use]
    pub fn counter(&self) -> f32 {
        (1. - (self.attack - RECOVERY).abs() / 0.18).max(0.)
    }

    #[must_use]
    pub fn chasing(&self) -> bool {
        self.attack <= 0. && self.rival > 0 && !self.finished()
    }

    /// Returns true only when a new punch starts.
    pub fn advance(&mut self, dt: f32, input: Exchange) -> bool {
        self.flash = (self.flash - dt).max(0.);
        if self.finished() || self.rival == 0 {
            self.rest = (self.rest - dt).max(0.);
            self.punch = (self.punch - dt).max(0.);
            self.attack = 0.;
            return false;
        }
        self.elapsed += dt;
        self.guarded = input.guard && self.punch <= 0.;
        let started = input.punch && !self.guarded && self.punch <= 0.;
        if started {
            self.left = !self.left;
            self.punch = PUNCH;
        }
        let close = input.distance <= REACH && input.height.abs() < 0.78;
        let front = input.facing >= 0.61;
        let before = self.punch;
        self.punch = (self.punch - dt).max(0.);
        if before > PUNCH - CONTACT && self.punch <= PUNCH - CONTACT && close && front {
            self.rival -= 1;
            self.feedback(Impact::Landed);
            if self.rival == 0 {
                self.rest = 1.25;
                self.attack = 0.;
                if self.finished() {
                    self.best = Some(self.best.map_or(self.elapsed, |t| t.min(self.elapsed)));
                }
                return started;
            }
        }
        if self.chasing() && input.distance <= 1.13 {
            self.attack = RECOVERY + self.warning();
        }
        let before = self.attack;
        self.attack = (self.attack - dt).max(0.);
        if before > RECOVERY && self.attack <= RECOVERY && close {
            if self.guarded && front {
                self.feedback(Impact::Blocked);
            } else {
                self.health -= 1;
                self.feedback(Impact::Hurt);
            }
        }
        started
    }

    #[must_use]
    pub fn just_hit(&self) -> bool {
        (self.flash - FLASH).abs() < f32::EPSILON
    }

    fn feedback(&mut self, impact: Impact) {
        self.last = impact;
        self.flash = FLASH;
    }
}

/// Apply one fixed step of gravity, including a jump only on contact.
#[must_use]
pub fn vertical_speed(speed: f32, grounded: bool, jump: bool, dt: f32) -> f32 {
    if grounded && jump {
        6.4
    } else if grounded && speed <= 0. {
        -1.
    } else {
        (speed - 19. * dt).max(-32.)
    }
}
