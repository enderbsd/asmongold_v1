//! Tic-tac-toe rules and a perfect (negamax) opponent. No rendering here.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Mark {
    X,
    O,
}

impl Mark {
    #[must_use]
    pub fn other(self) -> Mark {
        match self {
            Mark::X => Mark::O,
            Mark::O => Mark::X,
        }
    }
}

/// Cells in row-major order: 0 1 2 / 3 4 5 / 6 7 8.
pub type Board = [Option<Mark>; 9];

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Outcome {
    Win(Mark, [usize; 3]),
    Draw,
}

const LINES: [[usize; 3]; 8] = [
    [0, 1, 2],
    [3, 4, 5],
    [6, 7, 8],
    [0, 3, 6],
    [1, 4, 7],
    [2, 5, 8],
    [0, 4, 8],
    [2, 4, 6],
];

/// X always moves first, so the side to move follows from the mark count.
#[must_use]
pub fn to_move(board: &Board) -> Mark {
    if board.iter().flatten().count().is_multiple_of(2) {
        Mark::X
    } else {
        Mark::O
    }
}

#[must_use]
pub fn outcome(board: &Board) -> Option<Outcome> {
    for line in LINES {
        if let [Some(a), Some(b), Some(c)] = line.map(|i| board[i])
            && a == b
            && b == c
        {
            return Some(Outcome::Win(a, line));
        }
    }
    board.iter().all(Option::is_some).then_some(Outcome::Draw)
}

/// The strongest move for the side to move, preferring faster wins and slower losses.
#[must_use]
pub fn best_move(board: &Board) -> Option<usize> {
    if outcome(board).is_some() {
        return None;
    }
    let turn = to_move(board);
    let mut scratch = *board;
    (0..9).filter(|&i| board[i].is_none()).max_by_key(|&i| {
        scratch[i] = Some(turn);
        let score = -negamax(&mut scratch, turn.other(), 1);
        scratch[i] = None;
        // Ties go to the lowest cell, so play is deterministic.
        (score, std::cmp::Reverse(i))
    })
}

/// The value of `board` for `turn`, the side to move.
fn negamax(board: &mut Board, turn: Mark, depth: i32) -> i32 {
    match outcome(board) {
        // Only the side that just moved can have won.
        Some(Outcome::Win(..)) => return depth - 10,
        Some(Outcome::Draw) => return 0,
        None => {}
    }
    let mut best = i32::MIN;
    for i in 0..9 {
        if board[i].is_none() {
            board[i] = Some(turn);
            best = best.max(-negamax(board, turn.other(), depth + 1));
            board[i] = None;
        }
    }
    best
}
