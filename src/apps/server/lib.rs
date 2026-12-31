//! The game server: each WebSocket connection plays its own games against the CPU, which the server holds.

use futures_util::{SinkExt, StreamExt};
use protocol::{Message, PLAYER, Reason, Score, ToClient, ToServer};
use rules::{Board, Outcome};
use std::fmt;
use std::io;
use std::net::SocketAddr;
use std::time::Duration;
use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::WebSocketStream;
use tokio_tungstenite::tungstenite::{self, Message as Frame};

/// How long the CPU waits before it moves, so its reply reads as a reply.
pub const CPU_DELAY: Duration = Duration::from_millis(350);

/// One connection's games: what it plays, without the connection.
#[derive(Default)]
pub struct Session {
    board: Board,
    score: Score,
}

impl Session {
    #[must_use]
    pub fn state(&self) -> ToClient {
        ToClient::State {
            board: self.board,
            outcome: rules::outcome(&self.board),
            score: self.score,
        }
    }

    /// Applies what the player did.
    ///
    /// # Errors
    /// The move breaks the rules; nothing changed.
    pub fn handle(&mut self, message: ToServer) -> Result<(), Reason> {
        match message {
            ToServer::NewGame => {
                self.board = Board::default();
                Ok(())
            }
            ToServer::Play(cell) => {
                let cell = usize::from(cell);
                if rules::outcome(&self.board).is_some() {
                    Err(Reason::GameOver)
                } else if rules::to_move(&self.board) != PLAYER {
                    Err(Reason::NotYourTurn)
                } else if cell >= self.board.len() {
                    Err(Reason::NoSuchCell)
                } else if self.board[cell].is_some() {
                    Err(Reason::Taken)
                } else {
                    self.place(cell);
                    Ok(())
                }
            }
        }
    }

    /// The CPU's move is due: the game goes on and it is the CPU's turn.
    #[must_use]
    pub fn cpu_to_move(&self) -> bool {
        rules::outcome(&self.board).is_none() && rules::to_move(&self.board) != PLAYER
    }

    /// The CPU plays its best move, if one is due.
    pub fn play_cpu(&mut self) {
        if self.cpu_to_move()
            && let Some(cell) = rules::best_move(&self.board)
        {
            self.place(cell);
        }
    }

    fn place(&mut self, cell: usize) {
        self.board[cell] = Some(rules::to_move(&self.board));
        match rules::outcome(&self.board) {
            Some(Outcome::Win(PLAYER, _)) => self.score.wins += 1,
            Some(Outcome::Win(..)) => self.score.losses += 1,
            Some(Outcome::Draw) => self.score.draws += 1,
            None => {}
        }
    }
}

/// Accepts connections until the listener fails, each on its own task.
///
/// # Errors
/// The listener stopped accepting.
pub async fn serve(listener: TcpListener) -> io::Result<()> {
    loop {
        let (stream, peer) = listener.accept().await?;
        tokio::spawn(async move {
            let socket = match tokio_tungstenite::accept_async(stream).await {
                Ok(socket) => socket,
                // Such as make's check that something listens.
                Err(e) => return println!("{peer}: no WebSocket handshake: {e}"),
            };
            println!("{peer}: joined");
            match play(socket).await {
                Ok(()) => println!("{peer}: left"),
                Err(e) => println!("{peer}: dropped: {e}"),
            }
        });
    }
}

/// Binds `address` and serves it.
///
/// # Errors
/// The address can't be bound, or the listener stopped accepting.
pub async fn run(address: SocketAddr) -> io::Result<()> {
    let listener = TcpListener::bind(address).await?;
    println!("serving ws://{}", listener.local_addr()?);
    serve(listener).await
}

/// Why a connection ended early.
enum Dropped {
    Socket(tungstenite::Error),
    Garbled(protocol::Error),
}

impl From<tungstenite::Error> for Dropped {
    fn from(e: tungstenite::Error) -> Self {
        Dropped::Socket(e)
    }
}

impl fmt::Display for Dropped {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Dropped::Socket(e) => write!(f, "{e}"),
            Dropped::Garbled(e) => write!(f, "not a message: {e}"),
        }
    }
}

/// Plays until the client closes: the stream ends once the close it sent has been answered.
async fn play(mut socket: WebSocketStream<TcpStream>) -> Result<(), Dropped> {
    let mut session = Session::default();
    socket.send(frame(&session.state())).await?;
    while let Some(frame_in) = socket.next().await {
        let Frame::Text(text) = frame_in? else {
            continue;
        };
        let message = ToServer::decode(text.as_str()).map_err(Dropped::Garbled)?;
        match session.handle(message) {
            Ok(()) => socket.send(frame(&session.state())).await?,
            Err(reason) => socket.send(frame(&ToClient::Rejected(reason))).await?,
        }
        if session.cpu_to_move() {
            tokio::time::sleep(CPU_DELAY).await;
            session.play_cpu();
            socket.send(frame(&session.state())).await?;
        }
    }
    Ok(())
}

fn frame(message: &ToClient) -> Frame {
    Frame::text(message.encode())
}
