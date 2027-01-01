mod art;

pub(crate) use art::Art;

use super::slots::{Action, Picker};
use super::theme::{BUTTON_HEIGHT, FOOTER_HEIGHT, ROW_STEP};
use super::{Overlay, about, settings, theme};
use crate::Move;
use crate::save::{SaveSlots, Status};
use crate::version::Version;

const BELOW_PLAY: f32 = 3.0 * ROW_STEP + FOOTER_HEIGHT;
/// The primary button's height: the panel's first row.
const PLAY_HEIGHT: f32 = 42.0;
/// The panel's margin within its frame, each side.
const MARGIN: f32 = 28.0;
/// The panel as tall as the settings page in it: its title, the settings' tabs and body, its margin and footer.
const SETTINGS_HEIGHT: f32 = 54.0 + settings::HEIGHT + MARGIN + FOOTER_HEIGHT;

enum Choice {
    Continue,
    NewGame,
    Settings,
    About,
    Exit,
    Back,
}

/// Which game this is, in the screen's bottom right corner.
fn version_line(painter: &egui::Painter, screen: egui::Rect, version: Version) {
    painter.text(
        screen.right_bottom() - egui::vec2(12.0, 8.0),
        egui::Align2::RIGHT_BOTTOM,
        version.to_string(),
        theme::font(14.0),
        theme::MUTED,
    );
}

pub(crate) fn window(
    ctx: &egui::Context,
    art: &mut Option<Art>,
    (overlay, version, slots): (&mut Overlay, Version, &SaveSlots),
    moved: &mut Option<Move>,
    settings: &mut settings::Settings<'_>,
) {
    let art = art.get_or_insert_with(|| Art::new(ctx));
    let screen = ctx.content_rect();
    let painter = ctx.layer_painter(egui::LayerId::background());
    let width = (screen.width() - 32.0).clamp(260.0, 404.0);
    let panel = egui::vec2(width, 2.0 * MARGIN + PLAY_HEIGHT + BELOW_PLAY);
    let gap = (screen.height() * 0.046).clamp(12.0, 40.0);
    let height = (screen.width() * 0.5 / art.aspect())
        .min(screen.height() * 0.3)
        .min((screen.height() - panel.y - gap - 24.0).max(0.0));
    let bottom = screen.center() + egui::vec2(0.0, (height + gap + panel.y) * 0.5);
    let title = egui::Align2::CENTER_BOTTOM.anchor_size(bottom, panel);
    let inner = title.shrink(MARGIN);
    let mut rect = title;
    if *overlay == Overlay::Settings {
        let room = bottom.y - screen.top() - gap - height.min(64.0) - 16.0;
        rect.min.y = bottom.y - room.clamp(panel.y, SETTINGS_HEIGHT);
        // And the dialog's width, where the screen has it.
        let wider = ((settings::WIDTH.min(screen.width() - 32.0) - width) / 2.0).max(0.0);
        rect = rect.expand2(egui::vec2(wider, 0.0));
    }
    let logo_height = height.min((rect.top() - screen.top() - gap - 16.0).max(0.0));
    let logo = egui::Align2::CENTER_BOTTOM.anchor_size(
        rect.center_top() - egui::vec2(0.0, gap),
        egui::vec2(logo_height * art.aspect(), logo_height),
    );
    art.paint(&painter, screen, logo, ctx.input(|i| i.time));
    // After the art, whose light would otherwise fall over it.
    version_line(&painter, screen, version);

    let choice = egui::Area::new("title_screen".into())
        .fixed_pos(rect.min)
        .default_size(rect.size())
        .constrain(false)
        .show(ctx, |ui| {
            ui.set_min_size(rect.size());
            super::focus::claim(ui, super::focus::Scope::Title);
            theme::frame(ui.painter(), rect);
            match *overlay {
                Overlay::None => {
                    let play = egui::Rect::from_min_size(
                        inner.min,
                        egui::vec2(inner.width(), PLAY_HEIGHT),
                    );
                    if theme::button(ui, play, "Continue", true, slots.can_continue()) {
                        return Some(Choice::Continue);
                    }
                    let new_game = egui::Rect::from_min_size(
                        play.left_bottom() + egui::vec2(0.0, ROW_STEP - BUTTON_HEIGHT),
                        egui::vec2(inner.width(), BUTTON_HEIGHT),
                    );
                    if theme::button(ui, new_game, "New Game", false, true) {
                        return Some(Choice::NewGame);
                    }
                    if let Status::Failed(slot) = slots.status {
                        ui.painter().text(
                            inner.right_bottom() - egui::vec2(0., 8.),
                            egui::Align2::RIGHT_BOTTOM,
                            format!("Slot {} could not be saved", slot.number()),
                            theme::font(16.),
                            theme::IVORY,
                        );
                    }
                }
                Overlay::Slots(picker) => page(ui, rect, picker.title(), |ui| {
                    picker.show(ui, slots, overlay, moved);
                }),
                Overlay::Settings => page(ui, rect, "Settings", |ui| settings.show(ui)),
                Overlay::About => page(ui, rect, "About", |ui| about::section(ui, version)),
            }
            footer(ui, inner, *overlay)
        })
        .inner;
    match choice {
        Some(Choice::Continue) => *overlay = Overlay::Slots(Picker::new(Action::Continue)),
        Some(Choice::NewGame) => *overlay = Overlay::Slots(Picker::new(Action::New)),
        Some(Choice::Settings) => *overlay = Overlay::Settings,
        Some(Choice::About) => *overlay = Overlay::About,
        Some(Choice::Exit) => *moved = Some(Move::Quit),
        Some(Choice::Back) => *overlay = super::settings_toggled(*overlay),
        None => {}
    }
}

fn page(ui: &mut egui::Ui, rect: egui::Rect, title: &str, body: impl FnOnce(&mut egui::Ui)) {
    ui.painter().text(
        rect.center_top() + egui::vec2(0.0, 30.0),
        egui::Align2::CENTER_CENTER,
        title,
        theme::font(28.0),
        theme::IVORY,
    );
    let inner = rect.shrink(MARGIN);
    let content = inner
        .with_min_y(rect.top() + 54.0)
        .with_max_y(inner.bottom() - FOOTER_HEIGHT);
    ui.scope_builder(egui::UiBuilder::new().max_rect(content), |ui| {
        ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
        ui.spacing_mut().interact_size.y = 24.0;
        body(ui);
    });
}

fn footer(ui: &egui::Ui, inner: egui::Rect, page: Overlay) -> Option<Choice> {
    let mut choice = None;
    if page == Overlay::None {
        let about = egui::Align2::LEFT_BOTTOM.anchor_size(
            inner.left_bottom() - egui::vec2(0.0, FOOTER_HEIGHT),
            egui::vec2(inner.width(), BUTTON_HEIGHT),
        );
        let settings = about.translate(egui::vec2(0.0, -ROW_STEP));
        if theme::button(ui, settings, "Settings", false, true) {
            choice = Some(Choice::Settings);
        }
        if theme::button(ui, about, "About", false, true) {
            choice = Some(Choice::About);
        }
    }
    let (label, action) = if page == Overlay::None {
        ("Exit", Choice::Exit)
    } else {
        ("Back", Choice::Back)
    };
    if theme::footer_button(ui, inner, label) {
        choice = Some(action);
    }
    choice
}
