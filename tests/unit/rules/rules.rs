//! The rules and the opponent, from outside: outcomes, forced moves, and that the opponent never loses.

use rules::{Board, Mark, Outcome, best_move, outcome, to_move};

fn parse(s: &str) -> Board {
    let mut board = [None; 9];
    for (cell, c) in board
        .iter_mut()
        .zip(s.chars().filter(|c| !c.is_whitespace()))
    {
        *cell = match c {
            'X' => Some(Mark::X),
            'O' => Some(Mark::O),
            _ => None,
        };
    }
    board
}

#[test]
fn detects_wins_and_draws() {
    assert_eq!(
        outcome(&parse("XXX OO. ...")),
        Some(Outcome::Win(Mark::X, [0, 1, 2]))
    );
    assert_eq!(
        outcome(&parse("XO. XO. .O.")),
        Some(Outcome::Win(Mark::O, [1, 4, 7]))
    );
    assert_eq!(outcome(&parse("XOX XOO OXX")), Some(Outcome::Draw));
    assert_eq!(outcome(&parse("XO. ... ...")), None);
}

#[test]
fn takes_a_win_over_a_block() {
    // O to move: O wins at 5; X threatens 2.
    assert_eq!(best_move(&parse("XX. OO. X..")), Some(5));
}

#[test]
fn blocks_a_threat() {
    assert_eq!(best_move(&parse("XX. .O. ...")), Some(2));
}

/// Against every possible sequence of X moves, the O opponent never loses.
#[test]
fn opponent_never_loses() {
    fn explore(board: &mut Board) {
        match outcome(board) {
            Some(Outcome::Win(winner, _)) => {
                assert_eq!(winner, Mark::O, "X beat the opponent: {board:?}");
            }
            Some(Outcome::Draw) => {}
            None if to_move(board) == Mark::O => {
                let i = best_move(board).unwrap();
                board[i] = Some(Mark::O);
                explore(board);
                board[i] = None;
            }
            None => {
                for i in 0..9 {
                    if board[i].is_none() {
                        board[i] = Some(Mark::X);
                        explore(board);
                        board[i] = None;
                    }
                }
            }
        }
    }
    explore(&mut [None; 9]);
}
