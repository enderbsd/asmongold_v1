//! The range clock only advances while the pointer is captured.
pub const PLATES: usize = 8;
pub const MAGAZINE: u8 = 12;

#[derive(Clone, Debug)]
pub struct Drill {
    down: [bool; PLATES],
    pub shots: u32,
    pub ammo: u8,
    pub elapsed: f32,
    pub reload: f32,
    pub recoil: f32,
    pub hit: f32,
    pub best: Option<f32>,
}

impl Default for Drill {
    fn default() -> Self {
        Self {
            down: [false; PLATES],
            shots: 0,
            ammo: MAGAZINE,
            elapsed: 0.,
            reload: 0.,
            recoil: 0.,
            hit: 0.,
            best: None,
        }
    }
}

impl Drill {
    #[must_use]
    pub fn hits(&self) -> usize {
        self.down.iter().filter(|&&v| v).count()
    }

    #[must_use]
    pub fn finished(&self) -> bool {
        self.down.iter().all(|&v| v)
    }

    pub fn restart(&mut self) {
        *self = Self {
            best: self.best,
            ..Self::default()
        };
    }

    pub fn advance(&mut self, dt: f32, active: bool) {
        self.recoil = (self.recoil - dt * 6.5).max(0.);
        self.hit = (self.hit - dt * 4.).max(0.);
        if !active || self.finished() {
            return;
        }
        self.elapsed += dt;
        if self.reload > 0. {
            self.reload = (self.reload - dt).max(0.);
            if self.reload <= 0. {
                self.ammo = MAGAZINE;
            }
        }
    }

    pub fn reload(&mut self) {
        if self.ammo < MAGAZINE && self.reload <= 0. && !self.finished() {
            self.reload = 1.;
        }
    }

    pub fn fire(&mut self) -> bool {
        if self.finished() || self.reload > 0. || self.recoil > 0. || self.ammo == 0 {
            return false;
        }
        self.shots += 1;
        self.ammo -= 1;
        self.recoil = 1.;
        if self.ammo == 0 {
            self.reload();
        }
        true
    }

    pub fn strike(&mut self, index: usize) -> bool {
        let Some(plate) = self.down.get_mut(index) else {
            return false;
        };
        if *plate {
            return false;
        }
        *plate = true;
        self.hit = 1.;
        if self.finished() {
            self.best = Some(self.best.map_or(self.elapsed, |t| t.min(self.elapsed)));
            self.reload = 0.;
        }
        true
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
