//! What the client and the server say over a WebSocket: one text frame per message, in JSON.
//!
//! The server holds the game. The client sends what the player does and draws the state it gets back.
//!
//! Text, not binary: in the browser, quad-net 0.1.2 receives every binary frame as empty (its `try_recv` reads the
//! length of the message's wrapper object, not of its data).

use rules::{Board, Mark, Outcome};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

/// The server on this machine (make servers-up). The only address until one is hosted.
pub const LOCAL_SERVER: &str = "ws://127.0.0.1:8001";

/// The player is X and moves first; the server's CPU is O.
pub const PLAYER: Mark = Mark::X;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ToServer {
    /// Clears the board. A game left unfinished is not scored.
    NewGame,
    /// The player's mark in cell 0..9, row-major.
    Play(u8),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ToClient {
    State {
        board: Board,
        outcome: Option<Outcome>,
        score: Score,
    },
    Rejected(Reason),
}

/// Finished games this connection has played, from the player's side.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Score {
    pub wins: u32,
    pub losses: u32,
    pub draws: u32,
}

/// Why the server refused a `Play`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Reason {
    NoSuchCell,
    Taken,
    NotYourTurn,
    GameOver,
}

pub use serde_json::Error;

/// A message either side sends: its frame's text.
pub trait Message: Serialize + DeserializeOwned {
    /// # Panics
    /// Never: every message is plain data with string keys.
    fn encode(&self) -> String {
        serde_json::to_string(self).expect("a message always serializes")
    }

    /// # Errors
    /// The text is not one whole message of this type.
    fn decode(text: &str) -> Result<Self, Error> {
        serde_json::from_str(text)
    }
}

impl Message for ToServer {}
impl Message for ToClient {}
