use std::sync::Arc;

use egui::{
    self, Align2, Color32, ColorImage, Mesh, Painter, Pos2, Rect, Shape, TextureHandle,
    TextureOptions, Vec2, pos2, vec2,
};

use super::super::theme;

pub(super) const UV: Rect = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));

/// The game's name, as the title screen shows it.
const WORDMARK: &str = crate::NAME;
/// The size the wordmark is measured at: its shape is the same at every size.
const MEASURED: f32 = 100.0;

pub(crate) struct Art {
    glow: TextureHandle,
    /// The wordmark's height at [`MEASURED`], and its width over its height.
    wordmark: (f32, f32),
    grid: Option<Grid>,
    start: f64,
}

impl Art {
    pub(super) fn new(ctx: &egui::Context) -> Self {
        let mut glow = Vec::with_capacity(128 * 128);
        for y in -64i16..64 {
            for x in -64i16..64 {
                let r = (vec2(f32::from(x), f32::from(y)) + Vec2::splat(0.5)) / 64.0;
                glow.push(Color32::WHITE.gamma_multiply((1.0 - r.length()).max(0.0).powi(2)));
            }
        }
        let measured = ctx.fonts_mut(|fonts| {
            fonts
                .layout_no_wrap(WORDMARK.to_owned(), theme::font(MEASURED), Color32::WHITE)
                .size()
        });
        Self {
            glow: ctx.load_texture(
                "soft light",
                ColorImage::new([128, 128], glow),
                TextureOptions::LINEAR,
            ),
            wordmark: (measured.y, measured.x / measured.y),
            grid: None,
            start: ctx.input(|i| i.time),
        }
    }

    pub(super) fn aspect(&self) -> f32 {
        self.wordmark.1
    }

    pub(super) fn paint(&mut self, p: &Painter, screen: Rect, logo: Rect, now: f64) {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "seconds since the title screen opened"
        )]
        let seconds = (now - self.start) as f32;
        if self.grid.as_ref().is_none_or(|grid| grid.screen != screen) {
            self.grid = Some(Grid::new(screen));
        }
        if let Some(grid) = &self.grid {
            grid.paint(p, seconds);
        }
        let halo = Rect::from_center_size(logo.center(), logo.size() * vec2(2.3, 3.7));
        p.image(
            self.glow.id(),
            halo,
            UV,
            Color32::from_rgb_additive(14, 45, 91),
        );
        self.motes(p, screen, seconds);
        if logo.is_positive() {
            let font = theme::font(MEASURED * logo.height() / self.wordmark.0);
            let shadow = Color32::from_black_alpha(170);
            let depth = vec2(0.0, logo.height() * 0.025);
            p.text(
                logo.center() + depth,
                Align2::CENTER_CENTER,
                WORDMARK,
                font.clone(),
                shadow,
            );
            p.text(
                logo.center(),
                Align2::CENTER_CENTER,
                WORDMARK,
                font,
                theme::GOLD,
            );
        }
    }

    fn motes(&self, p: &Painter, screen: Rect, seconds: f32) {
        let mut lights = Mesh::with_texture(self.glow.id());
        for i in 0..20u8 {
            let seed = f32::from(i);
            let age = (seconds / (11.0 + f32::from(i % 7)) + seed * 0.378).fract();
            let x = (0.027 + seed * 0.618).fract();
            let y = (0.21 + seed * 0.719).fract() + 0.24 * (0.5 - age);
            let at =
                screen.lerp_inside(vec2(x, y)) + vec2(13.0 * (seconds * 0.45 + seed).sin(), 0.0);
            let strength = (age * std::f32::consts::PI).sin();
            let size = 4.0 + f32::from(i % 4);
            let color = Color32::from_rgb_additive(255, 196, 94).gamma_multiply(strength);
            for (diameter, tint) in [(size * 3.6, color.gamma_multiply(0.21)), (size, color)] {
                lights.add_rect_with_uv(
                    Rect::from_center_size(at, Vec2::splat(diameter)),
                    UV,
                    tint,
                );
            }
        }
        p.add(Shape::mesh(lights));
    }
}

struct Grid {
    screen: Rect,
    radius: f32,
    lines: Arc<Mesh>,
}

impl Grid {
    fn new(screen: Rect) -> Self {
        let mut grid = Self {
            screen,
            radius: (screen.width().max(screen.height()) / 18.0).max(42.0),
            lines: Arc::default(),
        };
        let mut mesh = Mesh::default();
        for col in -7..=7i16 {
            for row in -6..=6i16 {
                let centre = grid.at(col, row);
                if !screen.expand(grid.radius).contains(centre) {
                    continue;
                }
                // Each cell owns three edges. Its neighbours supply the other three.
                for edge in grid.corners(centre)[..4].windows(2) {
                    let [a, b] = [edge[0], edge[1]];
                    let (start, end) = (grid.ink(a), grid.ink(b));
                    if start == Color32::TRANSPARENT && end == Color32::TRANSPARENT {
                        continue;
                    }
                    let n = (b - a).normalized().rot90() * 0.55;
                    let base = u32::try_from(mesh.vertices.len()).expect("bounded title grid");
                    mesh.colored_vertex(a + n, start);
                    mesh.colored_vertex(a - n, start);
                    mesh.colored_vertex(b + n, end);
                    mesh.colored_vertex(b - n, end);
                    mesh.add_triangle(base, base + 1, base + 2);
                    mesh.add_triangle(base + 1, base + 2, base + 3);
                }
            }
        }
        grid.lines = Arc::new(mesh);
        grid
    }

    fn ink(&self, point: Pos2) -> Color32 {
        let delta = (point - self.screen.center()) / self.screen.size().max(Vec2::splat(1.0));
        let fade = (1.0 - delta.length_sq() * 4.0).max(0.0);
        Color32::from_rgb_additive(20, 39, 60).gamma_multiply(fade)
    }

    fn at(&self, col: i16, row: i16) -> Pos2 {
        let y = f32::from(row) + 0.5 * f32::from(col.rem_euclid(2));
        self.screen.center() + vec2(1.5 * f32::from(col), 3.0_f32.sqrt() * y) * self.radius
    }

    fn corners(&self, centre: Pos2) -> [Pos2; 6] {
        [0u8, 1, 2, 3, 4, 5].map(|i| {
            centre + Vec2::angled(f32::from(i) * std::f32::consts::TAU / 6.0) * self.radius
        })
    }

    fn paint(&self, p: &Painter, seconds: f32) {
        p.add(Shape::mesh(Arc::clone(&self.lines)));
        let side = if seconds.rem_euclid(14.0) < 7.0 {
            1
        } else {
            -1
        };
        let time = seconds.rem_euclid(7.0);
        for (i, (x, y)) in (0u8..).zip([(5, 0), (4, 0), (4, -1), (3, -2)]) {
            let strength = (1.0 - (time - 1.0 - f32::from(i) * 0.55).abs()).max(0.0);
            if strength > 0.0 {
                let centre = self.at(side * x, y);
                let ink = Color32::from_rgb_additive(40, 92, 150).gamma_multiply(strength);
                p.add(Shape::convex_polygon(
                    self.corners(centre).to_vec(),
                    ink.gamma_multiply(0.12),
                    (1.3, ink),
                ));
            }
        }
    }
}
