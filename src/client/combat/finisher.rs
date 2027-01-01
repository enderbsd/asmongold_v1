//! A shuffled move deck and authored camera and impact keyframes in attack space.
use crate::RipPhase;
use bevy_math::Vec3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FinisherKind {
    Uppercut,
    Spartan,
    Backhand,
    Headbutt,
    Hammer,
    Haymaker,
    Knee,
    Clothesline,
    DoublePalm,
    Executioner,
}

#[derive(Clone, Copy, Debug)]
pub struct FinisherSpec {
    /// Linear and angular velocity in the attacker's right, up, forward basis.
    pub launch: Vec3,
    pub spin: Vec3,
    /// Orbit degrees, height above eye and radius from the action at snap, hit, exit.
    pub camera: [Vec3; 3],
    pub zoom: f32,
    pub kick: f32,
    pub particles: u8,
}

impl FinisherKind {
    pub const ALL: [Self; 10] = [
        Self::Uppercut,
        Self::Spartan,
        Self::Backhand,
        Self::Headbutt,
        Self::Hammer,
        Self::Haymaker,
        Self::Knee,
        Self::Clothesline,
        Self::DoublePalm,
        Self::Executioner,
    ];

    /// The backhand uses the arm through contact. Other strikes need the hands free.
    #[must_use]
    pub const fn discard(self) -> RipPhase {
        match self {
            Self::Backhand => RipPhase::Impact,
            _ => RipPhase::Strike,
        }
    }

    #[must_use]
    pub fn spec(self) -> FinisherSpec {
        let (launch, spin, camera, zoom, kick, particles) = match self {
            Self::Uppercut => (
                [0., 19., 7.],
                [-9., 2., 0.],
                [[32., 0.2, 3.2], [52., -0.75, 2.9], [42., 0.55, 3.9]],
                9.,
                0.36,
                26,
            ),
            Self::Spartan => (
                [0., 6., 28.],
                [-5., 1., 0.],
                [[46., 0.35, 3.1], [78., 0.05, 3.4], [67., 0.45, 5.1]],
                7.,
                0.42,
                32,
            ),
            Self::Backhand => (
                [-18., 6., 10.],
                [0., -14., 6.],
                [[22., 0.3, 3.2], [56., 0.24, 3.1], [82., 0.25, 3.8]],
                8.,
                0.32,
                21,
            ),
            Self::Headbutt => (
                [0., 8., 15.],
                [-16., 0., 1.],
                [[40., 0.38, 2.7], [72., 0.1, 2.15], [56., 0.3, 3.1]],
                13.,
                0.38,
                18,
            ),
            Self::Hammer => (
                [0., -17., 8.],
                [13., 1., 0.],
                [[28., 1.45, 3.1], [46., 2.3, 2.4], [54., 1.25, 3.5]],
                6.,
                0.44,
                38,
            ),
            Self::Haymaker => (
                [-14., 7., 16.],
                [-3., -17., 2.],
                [[64., 0.46, 3.3], [27., 0.3, 3.0], [14., 0.6, 3.7]],
                10.,
                0.39,
                28,
            ),
            Self::Knee => (
                [2., 14., 10.],
                [12., -2., 2.],
                [[38., 0.28, 3.3], [66., -0.52, 2.8], [71., 0.1, 3.3]],
                10.,
                0.35,
                24,
            ),
            Self::Clothesline => (
                [-6., 8., 20.],
                [-19., 1., 0.],
                [[75., 0.2, 3.7], [62., 0.22, 3.1], [26., 0.32, 4.1]],
                5.,
                0.37,
                29,
            ),
            Self::DoublePalm => (
                [0., 4., 32.],
                [-2., 0., 0.],
                [[24., 0.75, 3.0], [6., 0.8, 3.3], [0., 1.2, 5.3]],
                12.,
                0.46,
                42,
            ),
            Self::Executioner => (
                [-9., 11., 17.],
                [-6., 12., 17.],
                [[15., 0.45, 3.45], [83., 0.12, 3.15], [112., 0.67, 4.35]],
                8.,
                0.41,
                33,
            ),
        };
        FinisherSpec {
            launch: launch.into(),
            spin: spin.into(),
            camera: camera.map(Vec3::from),
            zoom,
            kick,
            particles,
        }
    }
}

pub struct FinisherDeck {
    order: [FinisherKind; 10],
    cursor: usize,
    rng: fastrand::Rng,
}

impl Default for FinisherDeck {
    fn default() -> Self {
        Self::seeded(fastrand::u64(..))
    }
}

impl FinisherDeck {
    #[must_use]
    pub fn seeded(seed: u64) -> Self {
        Self {
            order: FinisherKind::ALL,
            cursor: 0,
            rng: fastrand::Rng::with_seed(seed),
        }
    }

    pub fn draw(&mut self) -> FinisherKind {
        if self.cursor == 0 || self.cursor == self.order.len() {
            let last = self.order[self.order.len() - 1];
            self.rng.shuffle(&mut self.order);
            if self.cursor != 0 && self.order[0] == last {
                let other = self.rng.usize(1..self.order.len());
                self.order.swap(0, other);
            }
            self.cursor = 0;
        }
        let selected = self.order[self.cursor];
        self.cursor += 1;
        selected
    }
}
