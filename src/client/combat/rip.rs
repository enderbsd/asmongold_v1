//! Wall-clock choreography. World time can stop without stalling the sequence.
use crate::smoothstep;
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RipPhase {
    Grab,
    Struggle,
    Snap,
    Flight,
    Release,
    Complete,
}

const GRAB: u64 = 180;
const SNAP: u64 = 600;
const FLIGHT: u64 = 670;
const RELEASE: u64 = 1060;
const END: u64 = 1300;

#[derive(Clone, Copy, Debug, Default)]
pub struct RipSequence {
    elapsed: Duration,
    previous: Duration,
}

impl RipSequence {
    pub fn advance(&mut self, delta: Duration) {
        self.previous = self.elapsed;
        self.elapsed = self
            .elapsed
            .saturating_add(delta)
            .min(Duration::from_millis(END));
    }

    #[must_use]
    pub fn phase(self) -> RipPhase {
        let t = self.elapsed.as_millis();
        if t < u128::from(GRAB) {
            RipPhase::Grab
        } else if t < u128::from(SNAP) {
            RipPhase::Struggle
        } else if t < u128::from(FLIGHT) {
            RipPhase::Snap
        } else if t < u128::from(RELEASE) {
            RipPhase::Flight
        } else if t < u128::from(END) {
            RipPhase::Release
        } else {
            RipPhase::Complete
        }
    }

    /// Edge checks also work when one long frame spans multiple transitions.
    #[must_use]
    pub fn entered(self, phase: RipPhase) -> bool {
        let start = Duration::from_millis(match phase {
            RipPhase::Grab => 0,
            RipPhase::Struggle => GRAB,
            RipPhase::Snap => SNAP,
            RipPhase::Flight => FLIGHT,
            RipPhase::Release => RELEASE,
            RipPhase::Complete => END,
        });
        self.previous < start && self.elapsed >= start
    }

    fn ramp(self, from: u64, to: u64) -> f32 {
        smoothstep(
            Duration::from_millis(from).as_secs_f32(),
            Duration::from_millis(to).as_secs_f32(),
            self.elapsed.as_secs_f32(),
        )
    }

    #[must_use]
    pub fn grip(self) -> f32 {
        self.ramp(0, GRAB) * (1. - self.ramp(RELEASE, END))
    }
    #[must_use]
    pub fn tension(self) -> f32 {
        self.ramp(GRAB, SNAP)
    }
    #[must_use]
    pub fn flight(self) -> f32 {
        self.ramp(FLIGHT, RELEASE)
    }
    #[must_use]
    pub fn zoom(self) -> f32 {
        self.ramp(0, SNAP) * (1. - self.ramp(RELEASE, END))
    }
    #[must_use]
    pub fn speed(self) -> f32 {
        match self.phase() {
            RipPhase::Grab | RipPhase::Complete => 1.,
            RipPhase::Struggle => 1. - 0.75 * self.tension(),
            RipPhase::Snap => 0.,
            RipPhase::Flight => 0.18,
            RipPhase::Release => 0.18 + 0.82 * self.ramp(RELEASE, END),
        }
    }
}
