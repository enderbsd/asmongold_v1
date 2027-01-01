use super::{BRASS, GOLD, IVORY, SHADE, diamond, outline};
use egui::{
    self, Color32, ColorImage, Id, Painter, Rect, Shape, TextureHandle, TextureOptions, vec2,
};

const SLATE: &str = "menu slate";

pub(super) fn install(ctx: &egui::Context) {
    let texture = ctx.load_texture(SLATE, slate(), TextureOptions::LINEAR);
    ctx.data_mut(|data| data.insert_temp(Id::new(SLATE), texture));
}

fn slate() -> ColorImage {
    let mut seed = 137_u32;
    let mut pixels = Vec::with_capacity(400 * 240);
    for y in 0..240u16 {
        for x in 0..400u16 {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let grain = seed.to_be_bytes()[0] / 28;
            let vein = (f32::from(x) * 0.032 + f32::from(y) * 0.047).sin();
            let tone = 17 + grain + u8::from(vein > 0.85) * 2;
            pixels.push(Color32::from_rgba_unmultiplied(
                tone - 5,
                tone,
                tone + 10,
                242,
            ));
        }
    }
    ColorImage::new([400, 240], pixels)
}

// Reserve the background before layout so windows can use their measured size.
pub(super) fn backdrop(p: &Painter, slot: egui::layers::ShapeIdx, rect: Rect) {
    let stone = p
        .ctx()
        .data(|data| data.get_temp::<TextureHandle>(Id::new(SLATE)))
        .expect("menu texture installed with the fonts");
    let uv = Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0));
    p.set(
        slot,
        Shape::Vec(vec![
            Shape::rect_filled(rect.expand(3.0), 5, Color32::from_black_alpha(190)),
            Shape::image(stone.id(), rect, uv, Color32::WHITE),
        ]),
    );
    outline(p, rect, BRASS);
    outline(p, rect.shrink(4.0), SHADE);
    for corner in [
        rect.left_top(),
        rect.right_top(),
        rect.left_bottom(),
        rect.right_bottom(),
    ] {
        let delta = rect.center() - corner;
        let at = corner + vec2(delta.x.signum(), delta.y.signum()) * 4.0;
        let points = (0..6u8)
            .map(|i| at + egui::Vec2::angled(f32::from(i) * std::f32::consts::TAU / 6.0) * 8.0)
            .collect();
        p.add(Shape::convex_polygon(
            points,
            Color32::from_rgb(11, 27, 46),
            (1.0, GOLD),
        ));
        diamond(p, at, 4.0, Color32::from_rgb(78, 159, 230));
        diamond(p, at - vec2(0.5, 1.0), 1.6, IVORY);
    }
    for at in [rect.center_top(), rect.center_bottom()] {
        for side in [-1.0_f32, 1.0] {
            let offset = |x: f32| at + vec2(side * x, 0.0);
            p.line_segment([offset(10.0), offset(64.0)], (1.0, GOLD));
            diamond(p, offset(13.0), 2.5, GOLD);
        }
        diamond(p, at, 8.0, BRASS);
        diamond(p, at, 6.0, Color32::from_rgb(14, 31, 51));
        diamond(p, at, 3.5, GOLD);
    }
}
