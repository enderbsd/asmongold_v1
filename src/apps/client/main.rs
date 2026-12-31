#![windows_subsystem = "windows"]

//! The game's client: draws the game the server holds and sends it the player's clicks.

use macroquad::prelude::*;
use net::{Connection, State};
use protocol::{LOCAL_SERVER, PLAYER, Score, ToClient, ToServer};
use rules::{Board, Mark, Outcome};

const BACKGROUND: Color = color_u8!(29, 32, 33, 255);
const GRID: Color = color_u8!(168, 153, 132, 255);
const TEXT: Color = color_u8!(235, 219, 178, 255);
const X_COLOR: Color = color_u8!(251, 73, 52, 255);
const O_COLOR: Color = color_u8!(131, 165, 152, 255);
const HEADER: f32 = 90.0;
/// Seconds to wait for the server before saying there is none: in the browser a failed connection never says so.
const PATIENCE: f64 = 3.0;

/// The game as the server last said it was.
struct Game {
    board: Board,
    outcome: Option<Outcome>,
    score: Score,
}

/// The connection to the server, and when it was opened.
struct Server {
    connection: Connection,
    opened_at: f64,
}

impl Server {
    fn open() -> Self {
        Server {
            connection: Connection::open(LOCAL_SERVER),
            opened_at: get_time(),
        }
    }

    /// Closed, or still connecting after `PATIENCE`.
    fn missing(&self) -> Option<String> {
        match self.connection.state() {
            State::Closed(why) => Some(why.clone()),
            State::Connecting if get_time() - self.opened_at > PATIENCE => {
                Some(format!("nothing answered in {PATIENCE} s"))
            }
            State::Connecting | State::Open => None,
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

    fn cell_at(&self, (mx, my): (f32, f32)) -> Option<u8> {
        let half = self.cell / 2.0;
        (0..9).find(|&i| {
            let c = self.center(usize::from(i));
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

fn draw(board: &Board, outcome: Option<Outcome>, layout: &Layout, status: &str, detail: &str) {
    clear_background(BACKGROUND);

    for (text, y, size) in [(status, 40.0, 36), (detail, 74.0, 24)] {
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

    if let Some(Outcome::Win(_, [a, _, c])) = outcome {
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
    let mut server = Server::open();
    let mut game: Option<Game> = None;

    loop {
        while let Some(message) = server.connection.poll() {
            match message {
                ToClient::State {
                    board,
                    outcome,
                    score,
                } => {
                    game = Some(Game {
                        board,
                        outcome,
                        score,
                    });
                }
                // A click the server had moved past; its state stands.
                ToClient::Rejected(_) => {}
            }
        }

        let layout = Layout::new();
        let clicked = is_mouse_button_pressed(MouseButton::Left);

        let (status, detail) = if let Some(why) = server.missing() {
            if clicked {
                server = Server::open();
                game = None;
            }
            (
                format!("No server at {LOCAL_SERVER}"),
                format!("{why}. Click to retry"),
            )
        } else if let Some(game) = &game {
            let status = match game.outcome {
                Some(outcome) => {
                    if clicked || is_key_pressed(KeyCode::R) {
                        server.connection.send(ToServer::NewGame);
                    }
                    match outcome {
                        Outcome::Win(PLAYER, _) => "You win! Click to play again",
                        Outcome::Win(..) => "CPU wins. Click to play again",
                        Outcome::Draw => "Draw. Click to play again",
                    }
                }
                None if rules::to_move(&game.board) == PLAYER => {
                    if clicked
                        && let Some(i) = layout.cell_at(mouse_position())
                        && game.board[usize::from(i)].is_none()
                    {
                        server.connection.send(ToServer::Play(i));
                    }
                    "Your move"
                }
                None => "CPU is thinking...",
            };
            let Score {
                wins,
                losses,
                draws,
            } = game.score;
            (
                status.to_owned(),
                format!("You {wins}   CPU {losses}   Draws {draws}"),
            )
        } else {
            (format!("Connecting to {LOCAL_SERVER}..."), String::new())
        };

        match &game {
            Some(game) => draw(&game.board, game.outcome, &layout, &status, &detail),
            None => draw(&[None; 9], None, &layout, &status, &detail),
        }
        next_frame().await;
    }
}
