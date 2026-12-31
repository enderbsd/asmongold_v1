//! Playing against a server through the client's own connection (`net`).

use net::{Connection, State};
use protocol::{PLAYER, Score, ToClient, ToServer};
use rules::{Board, Outcome};
use std::thread;
use std::time::{Duration, Instant};

/// Longer than any reply takes, the CPU's delay included.
const REPLY_WAIT: Duration = Duration::from_secs(10);

/// What a `ToClient::State` says.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Game {
    pub board: Board,
    pub outcome: Option<Outcome>,
    pub score: Score,
}

/// The next state the server sends.
///
/// # Panics
/// The server rejects a move, closes, or says nothing for `REPLY_WAIT`.
pub fn next_state(connection: &mut Connection) -> Game {
    let deadline = Instant::now() + REPLY_WAIT;
    loop {
        match connection.poll() {
            Some(ToClient::State {
                board,
                outcome,
                score,
            }) => {
                return Game {
                    board,
                    outcome,
                    score,
                };
            }
            Some(ToClient::Rejected(reason)) => panic!("the server rejected a move: {reason:?}"),
            None => {}
        }
        if let State::Closed(why) = connection.state() {
            panic!("the connection closed: {why}");
        }
        assert!(Instant::now() < deadline, "no state in {REPLY_WAIT:?}");
        thread::sleep(Duration::from_millis(2));
    }
}

/// Plays from `game` to the end, always taking the lowest empty cell, and returns how it ended.
///
/// # Panics
/// As `next_state`.
pub fn play_out(connection: &mut Connection, mut game: Game) -> Game {
    while game.outcome.is_none() {
        if rules::to_move(&game.board) == PLAYER {
            let cell = (0..9u8)
                .find(|&i| game.board[usize::from(i)].is_none())
                .expect("a game in progress has an empty cell");
            connection.send(ToServer::Play(cell));
        }
        game = next_state(connection);
    }
    game
}

/// Plays two games on one connection, the second after `NewGame`, and checks that the CPU won or drew both and that
/// the score counts them.
///
/// # Panics
/// The CPU lost, the score is wrong, or as `next_state`.
pub fn plays_two_games(address: &str) {
    let mut connection = Connection::open(address);
    let opening = next_state(&mut connection);
    let first = play_out(&mut connection, opening);
    connection.send(ToServer::NewGame);
    let fresh = next_state(&mut connection);
    assert_eq!(fresh.board, Board::default());
    let second = play_out(&mut connection, fresh);
    for game in [first, second] {
        assert!(
            !matches!(game.outcome, Some(Outcome::Win(PLAYER, _))),
            "the CPU lost: {game:?}"
        );
    }
    assert_eq!(second.score.wins, 0);
    assert_eq!(second.score.losses + second.score.draws, 2);
}
