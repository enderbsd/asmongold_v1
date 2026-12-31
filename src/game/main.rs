#![windows_subsystem = "windows"]

use macroquad::prelude::*;
use rules::{Board, Mark, Outcome};

const BACKGROUND: Color = color_u8!(29, 32, 33, 255);
const GRID: Color = color_u8!(168, 153, 132, 255);
const TEXT: Color = color_u8!(235, 219, 178, 255);
const X_COLOR: Color = color_u8!(251, 73, 52, 255);
const O_COLOR: Color = color_u8!(131, 165, 152, 255);
const HEADER: f32 = 90.0;
/// Seconds the opponent waits before moving, so its reply reads as a reply.
const CPU_DELAY: f64 = 0.35;

/// The player is X and moves first; the computer is O.
const PLAYER: Mark = Mark::X;

#[derive(Default)]
struct Tally {
    wins: u32,
    losses: u32,
    draws: u32,
}

impl Tally {
    fn record(&mut self, outcome: Outcome) {
        match outcome {
            Outcome::Win(PLAYER, _) => self.wins += 1,
            Outcome::Win(..) => self.losses += 1,
            Outcome::Draw => self.draws += 1,
        }
    }
}

/// The board's square on screen, recomputed each frame so it follows window resizes.
struct Layout {
    x: f32,
    y: f32,
    cell: f32,
}

impl Layout {
    fn new() -> Self {
        let side = (screen_width().min(screen_height() - HEADER) * 0.9).max(90.0);
        Layout {
            x: (screen_width() - side) / 2.0,
            y: HEADER + (screen_height() - HEADER - side) / 2.0,
            cell: side / 3.0,
        }
    }

    fn cell_at(&self, (mx, my): (f32, f32)) -> Option<usize> {
        let half = self.cell / 2.0;
        (0..9).find(|&i| {
            let c = self.center(i);
            (mx - c.x).abs() < half && (my - c.y).abs() < half
        })
    }

    fn center(&self, i: usize) -> Vec2 {
        const STEPS: [f32; 3] = [0.5, 1.5, 2.5];
        vec2(
            self.x + STEPS[i % 3] * self.cell,
            self.y + STEPS[i / 3] * self.cell,
        )
    }
}

fn place(board: &mut Board, i: usize, tally: &mut Tally) {
    board[i] = Some(rules::to_move(board));
    if let Some(outcome) = rules::outcome(board) {
        tally.record(outcome);
    }
}

fn draw(board: &Board, layout: &Layout, status: &str, tally: &Tally) {
    clear_background(BACKGROUND);

    let score = format!(
        "You {}   CPU {}   Draws {}",
        tally.wins, tally.losses, tally.draws
    );
    for (text, y, size) in [(status, 40.0, 36), (score.as_str(), 74.0, 24)] {
        let width = measure_text(text, None, size, 1.0).width;
        draw_text(
            text,
            (screen_width() - width) / 2.0,
            y,
            f32::from(size),
            TEXT,
        );
    }

    let side = layout.cell * 3.0;
    let thickness = layout.cell * 0.04;
    for offset in [layout.cell, 2.0 * layout.cell] {
        draw_line(
            layout.x + offset,
            layout.y,
            layout.x + offset,
            layout.y + side,
            thickness,
            GRID,
        );
        draw_line(
            layout.x,
            layout.y + offset,
            layout.x + side,
            layout.y + offset,
            thickness,
            GRID,
        );
    }

    let reach = layout.cell * 0.3;
    let stroke = layout.cell * 0.08;
    for (i, mark) in board.iter().enumerate() {
        let c = layout.center(i);
        match mark {
            Some(Mark::X) => {
                draw_line(
                    c.x - reach,
                    c.y - reach,
                    c.x + reach,
                    c.y + reach,
                    stroke,
                    X_COLOR,
                );
                draw_line(
                    c.x + reach,
                    c.y - reach,
                    c.x - reach,
                    c.y + reach,
                    stroke,
                    X_COLOR,
                );
            }
            Some(Mark::O) => draw_circle_lines(c.x, c.y, reach, stroke, O_COLOR),
            None => {}
        }
    }

    if let Some(Outcome::Win(_, [a, _, c])) = rules::outcome(board) {
        let (from, to) = (layout.center(a), layout.center(c));
        draw_line(from.x, from.y, to.x, to.y, stroke * 0.6, TEXT);
    }
}

fn conf() -> Conf {
    Conf {
        window_title: "Tic-Tac-Toe".to_owned(),
        window_width: 600,
        window_height: 690,
        ..Default::default()
    }
}

#[macroquad::main(conf)]
async fn main() {
    let mut board: Board = [None; 9];
    let mut tally = Tally::default();
    let mut cpu_moves_at: Option<f64> = None;

    loop {
        let layout = Layout::new();
        let clicked = is_mouse_button_pressed(MouseButton::Left);

        let status = match rules::outcome(&board) {
            Some(outcome) => {
                if clicked || is_key_pressed(KeyCode::R) {
                    board = [None; 9];
                }
                match outcome {
                    Outcome::Win(PLAYER, _) => "You win! Click to play again",
                    Outcome::Win(..) => "CPU wins. Click to play again",
                    Outcome::Draw => "Draw. Click to play again",
                }
            }
            None if rules::to_move(&board) == PLAYER => {
                if clicked
                    && let Some(i) = layout.cell_at(mouse_position())
                    && board[i].is_none()
                {
                    place(&mut board, i, &mut tally);
                }
                "Your move"
            }
            None => {
                let at = *cpu_moves_at.get_or_insert(get_time() + CPU_DELAY);
                if get_time() >= at {
                    cpu_moves_at = None;
                    if let Some(i) = rules::best_move(&board) {
                        place(&mut board, i, &mut tally);
                    }
                }
                "CPU is thinking..."
            }
        };

        draw(&board, &layout, status, &tally);
        next_frame().await;
    }
}
