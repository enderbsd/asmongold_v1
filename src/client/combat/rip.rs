//! The animation clock advances even when the simulation is frozen.
use crate::smoothstep;
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RipPhase {
    Grab,
    Struggle,
    Snap,
    Windup,
    Strike,
    Impact,
    Release,
    Complete,
}

impl RipPhase {
    const fn start(self) -> Duration {
        Duration::from_millis(match self {
            Self::Grab => 0,
            Self::Struggle => 100,
            Self::Snap => 260,
            Self::Windup => 300,
            Self::Strike => 415,
            Self::Impact => 550,
            Self::Release => 840,
            Self::Complete => 950,
        })
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct RipSequence {
    elapsed: Duration,
    previous: Duration,
}

impl RipSequence {
    /// Clamp sampling to a keyframe when one render frame spans several events.
    #[must_use]
    pub fn through(mut self, phase: RipPhase) -> Self {
        self.elapsed = self.elapsed.min(phase.start());
        self.previous = self.previous.min(self.elapsed);
        self
    }

    pub fn advance(&mut self, delta: Duration) {
        self.previous = self.elapsed;
        self.elapsed = self
            .elapsed
            .saturating_add(delta)
            .min(RipPhase::Complete.start());
    }

    #[must_use]
    pub fn phase(self) -> RipPhase {
        [
            RipPhase::Complete,
            RipPhase::Release,
            RipPhase::Impact,
            RipPhase::Strike,
            RipPhase::Windup,
            RipPhase::Snap,
            RipPhase::Struggle,
        ]
        .into_iter()
        .find(|phase| self.elapsed >= phase.start())
        .unwrap_or(RipPhase::Grab)
    }

    /// Crossing checks preserve all events, in order, even after a long frame.
    #[must_use]
    pub fn entered(self, phase: RipPhase) -> bool {
        self.previous < phase.start() && self.elapsed >= phase.start()
    }

    fn ramp(self, from: RipPhase, to: RipPhase) -> f32 {
        smoothstep(
            from.start().as_secs_f32(),
            to.start().as_secs_f32(),
            self.elapsed.as_secs_f32(),
        )
    }

    #[must_use]
    pub fn grip(self) -> f32 {
        self.ramp(RipPhase::Grab, RipPhase::Struggle) * (1. - self.recovery())
    }
    #[must_use]
    pub fn tension(self) -> f32 {
        self.ramp(RipPhase::Struggle, RipPhase::Snap)
    }
    #[must_use]
    pub fn windup(self) -> f32 {
        self.ramp(RipPhase::Windup, RipPhase::Strike)
    }
    #[must_use]
    pub fn strike(self) -> f32 {
        self.ramp(RipPhase::Strike, RipPhase::Impact)
    }
    #[must_use]
    pub fn follow(self) -> f32 {
        self.ramp(RipPhase::Impact, RipPhase::Release)
    }
    #[must_use]
    pub fn recovery(self) -> f32 {
        self.ramp(RipPhase::Release, RipPhase::Complete)
    }
    #[must_use]
    pub fn zoom(self) -> f32 {
        self.ramp(RipPhase::Grab, RipPhase::Snap) * (1. - self.recovery())
    }
    #[must_use]
    pub fn speed(self) -> f32 {
        match self.phase() {
            RipPhase::Grab | RipPhase::Complete => 1.,
            RipPhase::Struggle => 1. - 0.75 * self.tension(),
            RipPhase::Snap => 0.,
            RipPhase::Windup | RipPhase::Strike | RipPhase::Impact => 0.15,
            RipPhase::Release => 0.15 + 0.85 * self.recovery(),
        }
    }
}
