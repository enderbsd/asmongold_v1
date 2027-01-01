//! Fixed-step crowd and punch simulation on a flat XZ plane.
pub use bevy_math::Vec2;

pub const COUNT: u16 = 1_000;
pub const EDGE: f32 = 60.;
pub const STEP: f32 = 1. / 120.;
pub const REACH: f32 = 1.95;
pub const LAUNCH: f32 = 0.46;
const SWING: f32 = 0.29;
const CONTACT: f32 = 0.10;
const SPACING: f32 = 1.02;
const GRID: usize = 64;
const EDGE_LIMIT: Vec2 = Vec2::splat(EDGE - 0.5);

pub struct Monster {
    pub position: Vec2,
    pub launch: Vec2,
    pub down: f32,
    pub phase: f32,
    speed: f32,
}

impl Monster {
    fn new(index: u16) -> Self {
        // Sunflower spacing avoids both regular rows and overlapping random spawns.
        let i = f32::from(index);
        let angle = i * 2.399_963_1;
        let radius = (7. + 2.64 * i).sqrt();
        Self {
            position: Vec2::new(angle.sin(), -angle.cos()) * radius,
            launch: Vec2::ZERO,
            down: 0.,
            phase: angle,
            speed: 1.55 + 0.56 * (i * 5.17).sin(),
        }
    }

    fn cell(&self) -> usize {
        // Positions are clamped inside the outermost ring of two-metre cells.
        let cell = (self.position * 0.5 + Vec2::splat(32.)).as_uvec2();
        cell.y as usize * GRID + cell.x as usize
    }
}

#[derive(Default)]
pub struct Strike {
    pub started: bool,
    pub hits: usize,
    pub impact: Vec2,
}

pub struct Horde {
    pub monsters: Vec<Monster>,
    pub remaining: usize,
    pub left: bool,
    pub flash: f32,
    pub last_hits: usize,
    swing: f32,
    tick: u8,
    cells: Vec<Vec<usize>>,
}

impl Default for Horde {
    fn default() -> Self {
        Self {
            monsters: (0..COUNT).map(Monster::new).collect(),
            remaining: usize::from(COUNT),
            left: false,
            flash: 0.,
            last_hits: 0,
            swing: 0.,
            tick: 0,
            cells: vec![Vec::new(); GRID * GRID],
        }
    }
}

impl Horde {
    #[must_use]
    pub fn extension(&self) -> f32 {
        ((SWING - self.swing) / CONTACT)
            .min(self.swing / (SWING - CONTACT))
            .clamp(0., 1.)
    }

    /// Alternate hands. Only the contact tick applies damage, even when holding punch.
    pub fn step(&mut self, player: Vec2, forward: Vec2, height: f32, punch: bool) -> Strike {
        let mut result = Strike::default();
        self.flash = (self.flash - STEP).max(0.);
        if punch && self.swing <= 0. {
            self.left = !self.left;
            self.swing = SWING;
            result.started = true;
        }
        let before = self.swing;
        self.swing = (self.swing - STEP).max(0.);
        let contact = before > SWING - CONTACT && self.swing <= SWING - CONTACT && height < 0.75;
        for m in &mut self.monsters {
            if m.down > 0. {
                m.down = (m.down + STEP).min(LAUNCH);
                continue;
            }
            let offset = m.position - player;
            let distance = offset.length();
            let direction = offset.try_normalize().unwrap_or(forward);
            if contact && distance <= REACH && direction.dot(forward) >= 0.48 {
                m.down = STEP;
                m.launch = direction;
                self.remaining -= 1;
                result.hits += 1;
                result.impact = m.position;
                continue;
            }
            let travel = (distance - 1.28).clamp(0., STEP * m.speed);
            m.position -= direction * travel;
            m.phase += travel * 5.;
        }
        if result.hits > 0 {
            self.last_hits = result.hits;
            self.flash = 0.2;
        }
        self.tick = (self.tick + 1) % 4;
        if self.tick == 0 {
            self.separate();
        }
        for m in &mut self.monsters {
            if m.down > 0. {
                continue;
            }
            let offset = m.position - player;
            if offset.length_squared() < 1.20 * 1.20 {
                m.position = player + offset.try_normalize().unwrap_or(forward) * 1.20;
            }
            m.position = m.position.clamp(-EDGE_LIMIT, EDGE_LIMIT);
        }
        result
    }

    // Each monster checks only previously inserted neighbours. Resolve a pair once.
    fn separate(&mut self) {
        for cell in &mut self.cells {
            cell.clear();
        }
        for i in 0..self.monsters.len() {
            let (prior, rest) = self.monsters.split_at_mut(i);
            let m = &mut rest[0];
            if m.down > 0. {
                continue;
            }
            let cell = m.cell();
            for row in [cell - GRID, cell, cell + GRID] {
                for bucket in &self.cells[row - 1..=row + 1] {
                    for &j in bucket {
                        let other = &mut prior[j];
                        let offset = m.position - other.position;
                        if offset.length_squared() < SPACING * SPACING {
                            let push = offset.try_normalize().unwrap_or(Vec2::X)
                                * (SPACING - offset.length())
                                * 0.5;
                            m.position += push;
                            other.position -= push;
                        }
                    }
                }
            }
            self.cells[cell].push(i);
        }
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
