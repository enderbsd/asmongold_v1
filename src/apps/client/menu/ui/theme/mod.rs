mod frame;

use egui::{
    self, Align2, Color32, FontFamily, FontId, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Ui,
    vec2,
};

pub(super) const GARAMOND: &str = "garamond";

pub(super) const GOLD: Color32 = Color32::from_rgb(225, 195, 133);
pub(super) const BRASS: Color32 = Color32::from_rgb(143, 111, 62);
pub(super) const SHADE: Color32 = Color32::from_rgb(72, 56, 46);
pub(super) const IVORY: Color32 = Color32::from_rgb(248, 228, 183);

pub(super) fn font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(GARAMOND.into()))
}

pub(super) fn outline(p: &Painter, rect: Rect, color: Color32) {
    p.rect_stroke(rect, 2, (1.0, color), StrokeKind::Inside);
}

fn diamond(p: &Painter, centre: Pos2, radius: f32, color: Color32) {
    let x = vec2(radius, 0.0);
    let y = vec2(0.0, radius);
    p.add(Shape::convex_polygon(
        vec![centre - x, centre - y, centre + x, centre + y],
        color,
        Stroke::NONE,
    ));
}

const BLUE_HOT: Color32 = Color32::from_rgb(31, 82, 141);
const BLUE: Color32 = Color32::from_rgb(20, 54, 98);
const HOVER: Color32 = Color32::from_rgb(29, 49, 74);
const BUTTON: Color32 = Color32::from_rgb(21, 31, 44);
const NAVY: Color32 = Color32::from_rgb(12, 18, 28);
pub(super) const TEXT: Color32 = Color32::from_rgb(236, 230, 219);
pub(super) const MUTED: Color32 = Color32::from_rgb(163, 177, 193);

pub(super) fn install(ctx: &egui::Context) {
    ctx.add_font(egui::epaint::text::FontInsert::new(
        GARAMOND,
        egui::FontData::from_static(include_bytes!("../fonts/EBGaramond-Regular.ttf")),
        vec![egui::epaint::text::InsertFontFamily {
            family: FontFamily::Name(GARAMOND.into()),
            priority: egui::epaint::text::FontPriority::Highest,
        }],
    ));
    frame::install(ctx);
    ctx.all_styles_mut(style);
}

fn style(style: &mut egui::Style) {
    for (text, id) in &mut style.text_styles {
        match text {
            egui::TextStyle::Heading => *id = font(23.0),
            egui::TextStyle::Button => *id = font(17.0),
            egui::TextStyle::Monospace => id.size = 11.5,
            _ => id.size = 14.0,
        }
    }
    style.spacing.item_spacing = vec2(7.0, 4.0);
    style.spacing.button_padding = vec2(9.0, 3.0);
    style.spacing.menu_margin = egui::Margin::same(10);
    let v = &mut style.visuals;
    v.dark_mode = true;
    v.weak_text_color = Some(MUTED);
    v.window_fill = NAVY;
    v.panel_fill = NAVY;
    v.window_stroke = Stroke::new(1.0, BRASS);
    v.window_corner_radius = 2.into();
    v.extreme_bg_color = Color32::from_rgb(7, 12, 20);
    v.faint_bg_color = Color32::from_white_alpha(8);
    v.selection.bg_fill = BLUE;
    v.selection.stroke = Stroke::new(1.0, GOLD);
    v.slider_trailing_fill = true;
    v.hyperlink_color = Color32::from_rgb(123, 193, 250);
    v.interact_cursor = Some(egui::CursorIcon::PointingHand);
    for (widget, fill, edge, ink) in [
        (&mut v.widgets.noninteractive, NAVY, SHADE, TEXT),
        (&mut v.widgets.inactive, BUTTON, SHADE, GOLD),
        (&mut v.widgets.hovered, HOVER, GOLD, IVORY),
        (&mut v.widgets.active, BLUE_HOT, IVORY, IVORY),
        (&mut v.widgets.open, BLUE, BRASS, IVORY),
    ] {
        widget.bg_fill = fill;
        widget.weak_bg_fill = fill;
        widget.bg_stroke = Stroke::new(1.0, edge);
        widget.fg_stroke = Stroke::new(1.5, ink);
        widget.corner_radius = 2.into();
        widget.expansion = 0.0;
    }
    v.widgets.open.weak_bg_fill = Color32::from_rgba_unmultiplied(20, 54, 98, 85);
}

pub(super) fn frame(p: &Painter, rect: Rect) {
    frame::backdrop(p, p.add(Shape::Noop), rect);
}

pub(super) fn button(ui: &Ui, rect: Rect, label: &str, primary: bool, enabled: bool) -> bool {
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let response = ui.interact(rect, egui::Id::new(("menu action", label)), sense);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, label));
    let hot = enabled && (response.hovered() || response.has_focus());
    let p = ui.painter();
    let fill = match (primary, hot) {
        (true, true) => BLUE_HOT,
        (true, false) => BLUE,
        (false, true) => HOVER,
        (false, false) => BUTTON,
    };
    let ink = if hot {
        IVORY
    } else if enabled {
        GOLD
    } else {
        BRASS
    };
    if hot {
        p.rect_filled(
            rect.expand(2.0),
            4,
            Color32::from_rgba_unmultiplied(199, 151, 88, 52),
        );
    }
    p.rect_filled(rect, 2, fill);
    outline(
        p,
        rect,
        if hot {
            IVORY
        } else if primary {
            BRASS
        } else {
            SHADE
        },
    );
    if primary && rect.width() >= 200.0 {
        outline(p, rect.shrink(3.0), Color32::from_white_alpha(28));
        for dx in [-1.0, 1.0] {
            let at = rect.center() + vec2(dx * rect.width() * 0.28, 0.0);
            diamond(p, at, 3.5, ink);
            p.line_segment(
                [at + vec2(dx * 7.0, 0.0), at + vec2(dx * 30.0, 0.0)],
                (1.0, BRASS),
            );
        }
    }
    let down = response.is_pointer_button_down_on();
    p.text(
        rect.center() + vec2(0.0, if down { 2.0 } else { 1.0 }),
        Align2::CENTER_CENTER,
        label,
        font(if primary { 22.0 } else { 18.0 }),
        ink,
    );
    enabled
        && response
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
}

pub(super) const BUTTON_HEIGHT: f32 = 36.0;
pub(super) const ROW_STEP: f32 = BUTTON_HEIGHT + 10.0;
pub(super) const FOOTER_HEIGHT: f32 = ROW_STEP + 10.0;

pub(super) fn footer_button(ui: &Ui, inner: Rect, label: &str) -> bool {
    ui.painter()
        .hline(inner.x_range(), inner.bottom() - ROW_STEP, (1.0, SHADE));
    let rect = Align2::LEFT_BOTTOM.anchor_size(
        inner.left_bottom(),
        vec2(inner.width().min(110.0), BUTTON_HEIGHT),
    );
    button(ui, rect, label, false, true)
}

pub(super) fn heading(ui: &mut Ui, title: &str) {
    ui.label(egui::RichText::new(title).font(font(19.0)).color(GOLD));
}

/// The tabs in a row; the window in focus changes tab by the pad's tab buttons, around from the last to the first.
pub(super) fn tabs<'a, T: PartialEq + Clone>(
    ui: &mut Ui,
    selected: &mut T,
    tabs: impl ExactSizeIterator<Item = (T, &'a str)>,
) {
    use crate::input::actions::Action;
    let tabs: Vec<(T, &str)> = tabs.collect();
    let step = usize::from(super::focus::asked(ui, Action::TabNext))
        + usize::from(super::focus::asked(ui, Action::TabPrevious)) * (tabs.len() - 1);
    if step != 0
        && let Some(at) = tabs.iter().position(|(value, _)| value == selected)
    {
        *selected = tabs[(at + step) % tabs.len()].0.clone();
    }
    ui.columns(tabs.len(), |columns| {
        for (col, (value, label)) in columns.iter_mut().zip(tabs) {
            let active = *selected == value;
            let button =
                egui::Button::new(egui::RichText::new(label).font(font(18.0))).selected(active);
            if col
                .add_sized([col.available_width(), 32.0], button)
                .clicked()
            {
                *selected = value;
            }
        }
    });
}

/// A window over everything else, the screen dimmed behind it; it holds the keys' and the pad's focus.
pub(super) fn dialog(
    ctx: &egui::Context,
    title: &str,
    open: &mut bool,
    width: f32,
    resizable: bool,
    body: impl FnOnce(&mut Ui),
) {
    let id = egui::Id::new(Some(title));
    let layer = egui::LayerId::new(egui::Order::Foreground, id);
    let p = ctx.layer_painter(layer);
    ctx.memory_mut(|memory| memory.set_modal_layer(layer));
    super::focus::claim_layer(ctx, layer, super::focus::Scope::Dialog);
    p.rect_filled(ctx.content_rect(), 0, Color32::from_black_alpha(145));
    let slot = p.add(Shape::Noop);
    let measured = ctx.memory(|m| m.area_rect(id).is_some());
    let title = egui::RichText::new(title).font(font(28.0)).color(IVORY);
    let header = egui::Margin {
        left: 44,
        right: 14,
        top: 16,
        bottom: 6,
    };
    let content = egui::Margin {
        top: 8,
        ..egui::Margin::same(20)
    };
    let window = egui::Window::new(title)
        .id(id)
        .order(egui::Order::Foreground)
        .fade_in(false)
        .fade_out(false)
        .constrain_to(ctx.content_rect().shrink(10.0))
        .frame(egui::Frame::NONE.inner_margin(content))
        .title_frame(egui::Frame::NONE.inner_margin(header))
        .open(open)
        .pivot(Align2::CENTER_CENTER)
        .default_pos(ctx.content_rect().center())
        .default_width(width.min(ctx.content_rect().width() - 24.0))
        .collapsible(false)
        .resizable(resizable);
    if let Some(shown) = window.show(ctx, |ui| {
        ui.spacing_mut().item_spacing = vec2(10.0, 8.0);
        ui.spacing_mut().interact_size.y = 24.0;
        body(ui);
    }) && measured
    {
        frame::backdrop(&p, slot, shown.response.rect);
    }
}
