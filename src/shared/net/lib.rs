//! The client's connection to the game server: messages in and out, never blocking a frame.
//!
//! Natively a thread runs tungstenite; in the browser, macroquad's JS bundle holds the WebSocket (`quad_net`).

use protocol::{ToClient, ToServer};

#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(not(target_arch = "wasm32"))]
use native as platform;
#[cfg(target_arch = "wasm32")]
mod web;
#[cfg(target_arch = "wasm32")]
use web as platform;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum State {
    Connecting,
    Open,
    /// Ended, and why. Open a new connection to try again.
    Closed(String),
}

pub struct Connection(platform::Connection);

impl Connection {
    /// Starts connecting to `address` (`ws://host:port`) and returns at once.
    #[must_use]
    pub fn open(address: &str) -> Self {
        Connection(platform::Connection::open(address))
    }

    /// Sends `message` once the connection is open; a closed connection drops it.
    pub fn send(&mut self, message: ToServer) {
        self.0.send(message);
    }

    /// The next message from the server, if one has come.
    pub fn poll(&mut self) -> Option<ToClient> {
        self.0.poll()
    }

    /// As of the last `poll`.
    #[must_use]
    pub fn state(&self) -> &State {
        self.0.state()
    }
}
