//! A thread per connection runs tungstenite over a TCP stream whose reads time out, so it can also send.

use crate::State;
use protocol::{Message, ToClient, ToServer};
use std::io::ErrorKind;
use std::net::TcpStream;
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{Message as Frame, WebSocket};

/// The longest a read waits before the thread checks for messages to send.
const READ_WAIT: Duration = Duration::from_millis(5);
/// The longest a dropped connection waits for the server to answer its close.
const CLOSE_WAIT: Duration = Duration::from_secs(1);

type Socket = WebSocket<MaybeTlsStream<TcpStream>>;

enum Outbound {
    Message(ToServer),
    Close,
}

enum Event {
    Open,
    Message(ToClient),
    Closed(String),
}

pub struct Connection {
    outgoing: Sender<Outbound>,
    incoming: Receiver<Event>,
    state: State,
    thread: Option<JoinHandle<()>>,
}

impl Connection {
    pub fn open(address: &str) -> Self {
        let (outgoing, to_socket) = mpsc::channel();
        let (from_socket, incoming) = mpsc::channel();
        let address = address.to_owned();
        let thread = thread::spawn(move || {
            let why = match run(&address, &to_socket, &from_socket) {
                Ok(()) => "the connection closed".to_owned(),
                Err(e) => e,
            };
            // The client may be gone too, and then no one is left to tell.
            from_socket.send(Event::Closed(why)).ok();
        });
        Connection {
            outgoing,
            incoming,
            state: State::Connecting,
            thread: Some(thread),
        }
    }

    pub fn send(&mut self, message: ToServer) {
        // Fails only once the thread has ended, which poll reports as Closed.
        self.outgoing.send(Outbound::Message(message)).ok();
    }

    pub fn poll(&mut self) -> Option<ToClient> {
        loop {
            match self.incoming.try_recv() {
                Ok(Event::Open) => self.state = State::Open,
                Ok(Event::Message(message)) => return Some(message),
                Ok(Event::Closed(why)) => self.state = State::Closed(why),
                Err(TryRecvError::Empty | TryRecvError::Disconnected) => return None,
            }
        }
    }

    pub fn state(&self) -> &State {
        &self.state
    }
}

impl Drop for Connection {
    /// Closes the WebSocket with its closing handshake, so the server sees the client leave rather than vanish.
    fn drop(&mut self) {
        self.outgoing.send(Outbound::Close).ok();
        if let Some(thread) = self.thread.take() {
            // A thread that panicked has nothing left to close.
            thread.join().ok();
        }
    }
}

/// Connects, then sends what the client queued and passes on what the server says, until either side closes.
fn run(
    address: &str,
    to_socket: &Receiver<Outbound>,
    from_socket: &Sender<Event>,
) -> Result<(), String> {
    let (mut socket, _) = tungstenite::connect(address).map_err(|e| e.to_string())?;
    let MaybeTlsStream::Plain(stream) = socket.get_ref() else {
        return Err("only ws:// is supported".to_owned());
    };
    stream
        .set_read_timeout(Some(READ_WAIT))
        .map_err(|e| e.to_string())?;
    if from_socket.send(Event::Open).is_err() {
        return close(&mut socket);
    }
    loop {
        loop {
            match to_socket.try_recv() {
                Ok(Outbound::Message(message)) => socket
                    .send(Frame::text(message.encode()))
                    .map_err(|e| e.to_string())?,
                Err(TryRecvError::Empty) => break,
                Ok(Outbound::Close) | Err(TryRecvError::Disconnected) => return close(&mut socket),
            }
        }
        match socket.read() {
            Ok(Frame::Text(text)) => {
                let message =
                    ToClient::decode(text.as_str()).map_err(|e| format!("not a message: {e}"))?;
                if from_socket.send(Event::Message(message)).is_err() {
                    return close(&mut socket);
                }
            }
            // A close from the server is answered by the next read, which then ends.
            Ok(_) => {}
            Err(tungstenite::Error::ConnectionClosed) => return Ok(()),
            Err(e) if timed_out(&e) => {}
            Err(e) => return Err(e.to_string()),
        }
    }
}

/// Starts the closing handshake and reads until the server answers it, for at most `CLOSE_WAIT`.
fn close(socket: &mut Socket) -> Result<(), String> {
    socket.close(None).map_err(|e| e.to_string())?;
    let deadline = Instant::now() + CLOSE_WAIT;
    while Instant::now() < deadline {
        match socket.read() {
            Err(tungstenite::Error::ConnectionClosed) => return Ok(()),
            Ok(_) => {}
            Err(e) if timed_out(&e) => {}
            Err(e) => return Err(e.to_string()),
        }
    }
    Err(format!(
        "the server did not answer the close in {CLOSE_WAIT:?}"
    ))
}

fn timed_out(e: &tungstenite::Error) -> bool {
    matches!(e, tungstenite::Error::Io(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut))
}
