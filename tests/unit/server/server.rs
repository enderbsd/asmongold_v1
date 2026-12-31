//! The server: a session's rules on their own, then whole games over a real WebSocket on loopback.

use protocol::{Reason, ToClient, ToServer};
use rules::{Mark, Outcome};
use server::Session;

fn board_of(session: &Session) -> rules::Board {
    match session.state() {
        ToClient::State { board, .. } => board,
        ToClient::Rejected(reason) => panic!("state was a rejection: {reason:?}"),
    }
}

#[test]
fn rejects_what_breaks_the_rules() {
    let mut session = Session::default();
    assert_eq!(session.handle(ToServer::Play(9)), Err(Reason::NoSuchCell));
    assert_eq!(session.handle(ToServer::Play(4)), Ok(()));
    assert_eq!(session.handle(ToServer::Play(0)), Err(Reason::NotYourTurn));
    assert!(session.cpu_to_move());
    session.play_cpu();
    assert!(!session.cpu_to_move());
    assert_eq!(board_of(&session).iter().flatten().count(), 2);
    assert_eq!(session.handle(ToServer::Play(4)), Err(Reason::Taken));
}

#[test]
fn the_cpu_never_loses_and_the_score_counts() {
    let mut session = Session::default();
    for _ in 0..3 {
        session.handle(ToServer::NewGame).unwrap();
        loop {
            let board = board_of(&session);
            if let Some(outcome) = rules::outcome(&board) {
                assert!(!matches!(outcome, Outcome::Win(Mark::X, _)));
                assert_eq!(session.handle(ToServer::Play(0)), Err(Reason::GameOver));
                break;
            }
            let cell = (0..9u8).find(|&i| board[usize::from(i)].is_none()).unwrap();
            session.handle(ToServer::Play(cell)).unwrap();
            session.play_cpu();
        }
    }
    let ToClient::State { score, .. } = session.state() else {
        panic!("state was a rejection");
    };
    assert_eq!(score.wins, 0);
    assert_eq!(score.losses + score.draws, 3);
}

#[test]
fn new_game_clears_the_board() {
    let mut session = Session::default();
    session.handle(ToServer::Play(0)).unwrap();
    session.handle(ToServer::NewGame).unwrap();
    assert_eq!(board_of(&session), rules::Board::default());
}

#[test]
fn plays_over_a_websocket() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let listener = runtime
        .block_on(tokio::net::TcpListener::bind("127.0.0.1:0"))
        .unwrap();
    let address = listener.local_addr().unwrap();
    runtime.spawn(server::serve(listener));
    support::plays_two_games(&format!("ws://{address}"));
}
