//! `quad_net`'s WebSocket, which macroquad's JS bundle (`mq_js_bundle.js`) implements.
//!
//! Its JS never notices a close or an error: a connection that never opens stays Connecting, and one that drops stays
//! Open. The client shows a long Connecting as no server.

use crate::State;
use protocol::{Message, ToClient, ToServer};
use quad_net::web_socket::WebSocket;

pub struct Connection {
    socket: WebSocket,
    /// Sent once open: the JS throws on a send before then.
    queued: Vec<ToServer>,
    state: State,
}

impl Connection {
    pub fn open(address: &str) -> Self {
        match WebSocket::connect(address) {
            Ok(socket) => Connection {
                socket,
                queued: Vec::new(),
                state: State::Connecting,
            },
            Err(e) => unreachable!("quad_net's JS connect cannot fail here: {e:?}"),
        }
    }

    pub fn send(&mut self, message: ToServer) {
        match self.state {
            State::Connecting => self.queued.push(message),
            State::Open => self.socket.send_text(&message.encode()),
            State::Closed(_) => {}
        }
    }

    pub fn poll(&mut self) -> Option<ToClient> {
        if let State::Closed(_) = self.state {
            return None;
        }
        if self.state == State::Connecting && self.socket.connected() {
            self.state = State::Open;
            for message in std::mem::take(&mut self.queued) {
                self.socket.send_text(&message.encode());
            }
        }
        // A text frame's UTF-8.
        let bytes = self.socket.try_recv()?;
        let decoded = std::str::from_utf8(&bytes)
            .map_err(|e| e.to_string())
            .and_then(|text| ToClient::decode(text).map_err(|e| e.to_string()));
        match decoded {
            Ok(message) => Some(message),
            Err(e) => {
                self.state = State::Closed(format!("not a message: {e}"));
                None
            }
        }
    }

    pub fn state(&self) -> &State {
        &self.state
    }
}
