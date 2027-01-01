//! A game pad as the client reads it: sticks shaped, triggers 0 to 1, buttons by the names an Xbox pad gives them
//! (Steam's virtual pad on the Deck reports as one). No device here: `super::device` fills it, and tests do.

use bevy::math::Vec2;

/// Stick travel ignored around its rest, of 1.
const DEADZONE: f32 = 0.18;
/// Stick travel that already counts as all of it.
const FULL: f32 = 0.95;
/// A shaped stick past this in a direction nudges that way.
const NUDGE: f32 = 0.5;
/// The pad Steam gives a game in place of the player's own, by its USB vendor and product.
pub const STEAM_VIRTUAL_PAD: (u16, u16) = (0x28de, 0x11ff);

/// The devices an `SDL_GAMECONTROLLER_IGNORE_DEVICES` list names: `0xVVVV/0xPPPP` pairs between commas. Steam sets it
/// for the games it starts, naming the hardware behind its virtual pad.
#[must_use]
pub fn ignored_devices(list: &str) -> Vec<(u16, u16)> {
    let id = |hex: &str| u16::from_str_radix(hex.trim().trim_start_matches("0x"), 16).ok();
    list.split(',')
        .filter_map(|device| {
            let (vendor, product) = device.split_once('/')?;
            id(vendor).zip(id(product))
        })
        .collect()
}

/// A trigger past this is also its button.
pub const TRIGGER_PRESS: f32 = 0.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    A,
    B,
    X,
    Y,
    L1,
    R1,
    L2,
    R2,
    L3,
    R3,
    Start,
    Select,
    Up,
    Down,
    Left,
    Right,
}

impl Button {
    /// As a prompt names it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::A => "A",
            Self::B => "B",
            Self::X => "X",
            Self::Y => "Y",
            Self::L1 => "L1",
            Self::R1 => "R1",
            Self::L2 => "L2",
            Self::R2 => "R2",
            Self::L3 => "L3",
            Self::R3 => "R3",
            Self::Start => "Start",
            Self::Select => "Select",
            Self::Up => "D-pad up",
            Self::Down => "D-pad down",
            Self::Left => "D-pad left",
            Self::Right => "D-pad right",
        }
    }

    const fn bit(self) -> u32 {
        1 << self as u32
    }
}

/// A stick's raw position (each axis -1 to 1, up and right positive) as the game takes it: nothing inside the dead
/// zone, all of it by [`FULL`], and squared between so small tilts are fine ones.
#[must_use]
pub fn stick(raw: Vec2) -> Vec2 {
    let travel = raw.length();
    if travel <= DEADZONE {
        return Vec2::ZERO;
    }
    let reach = ((travel - DEADZONE) / (FULL - DEADZONE)).min(1.0);
    raw / travel * reach * reach
}

/// The pads' state for one frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PadState {
    /// Shaped by [`stick`].
    pub left: Vec2,
    pub right: Vec2,
    /// L2 and R2, each 0 to 1.
    pub triggers: (f32, f32),
    held: u32,
    pressed: u32,
    nudged: u32,
}

/// The directions a stick leans in, as the D-pad's buttons.
fn leaning(stick: Vec2) -> u32 {
    [
        (stick.y > NUDGE, Button::Up),
        (stick.y < -NUDGE, Button::Down),
        (stick.x < -NUDGE, Button::Left),
        (stick.x > NUDGE, Button::Right),
    ]
    .into_iter()
    .filter(|(leans, _)| *leans)
    .fold(0, |bits, (_, button)| bits | button.bit())
}

impl PadState {
    /// The sticks (shaped by [`stick`]) and triggers at these positions, no button held.
    #[must_use]
    pub fn at(left: Vec2, right: Vec2, triggers: (f32, f32)) -> Self {
        Self {
            left,
            right,
            triggers,
            held: 0,
            pressed: 0,
            nudged: 0,
        }
    }

    pub fn hold(&mut self, button: Button) {
        self.held |= button.bit();
    }

    #[must_use]
    pub fn held(&self, button: Button) -> bool {
        self.held & button.bit() != 0
    }

    /// Held this frame and not the one before.
    #[must_use]
    pub fn pressed(&self, button: Button) -> bool {
        self.pressed & button.bit() != 0
    }

    /// A step in a direction (`Up`, `Down`, `Left`, `Right`): its D-pad button pressed, or the left stick newly
    /// leaning that way.
    #[must_use]
    pub fn nudged(&self, direction: Button) -> bool {
        (self.pressed | self.nudged) & direction.bit() != 0
    }

    /// Whether the player is using the pad: a button held or a stick or trigger off its rest.
    #[must_use]
    pub fn active(&self) -> bool {
        self.held != 0
            || self.left != Vec2::ZERO
            || self.right != Vec2::ZERO
            || self.triggers != (0.0, 0.0)
    }

    /// Two pads as one: either's buttons, the further stick, the deeper trigger.
    pub fn merge(&mut self, other: &Self) {
        let further = |a: Vec2, b: Vec2| {
            if b.length_squared() > a.length_squared() {
                b
            } else {
                a
            }
        };
        self.left = further(self.left, other.left);
        self.right = further(self.right, other.right);
        self.triggers = (
            self.triggers.0.max(other.triggers.0),
            self.triggers.1.max(other.triggers.1),
        );
        self.held |= other.held;
    }

    /// This frame's state after `before`'s: its buttons newly held are the pressed ones.
    #[must_use]
    pub fn after(mut self, before: &Self) -> Self {
        self.pressed = self.held & !before.held;
        self.nudged = leaning(self.left) & !leaning(before.left);
        self
    }
}
