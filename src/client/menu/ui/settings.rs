use super::scale::{self, Scale};
use super::slots::{self, Action, Picker};
use super::{Overlay, theme};
use crate::audio::Mixer;
use crate::fov::{FOV_MAX, FOV_MIN, Fov};
use crate::save::{SaveSlots, Status};
use crate::{Move, WindowView, display};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Tab {
    #[default]
    Graphics,
    Interface,
    Controls,
    Sounds,
}

impl Tab {
    const ALL: [(Self, &str); 4] = [
        (Self::Graphics, "Graphics"),
        (Self::Interface, "Interface"),
        (Self::Controls, "Controls"),
        (Self::Sounds, "Sounds"),
    ];
}

/// What every tab's body fits in.
const TAB_HEIGHT: f32 = 252.0;
/// The tabs and a tab's body, with the space between and after them.
pub(super) const HEIGHT: f32 = 32.0 + 2.0 + TAB_HEIGHT + 24.0;
/// The dialog's width, and the title screen's page's.
pub(super) const WIDTH: f32 = 560.0;

fn sounds_section(ui: &mut egui::Ui, mixer: &mut Mixer, saved: &mut Option<Mixer>) {
    let saved = saved.get_or_insert(*mixer);
    let mut next = *mixer;
    let mut dragging = false;
    let slider_width = (ui.available_width() - 222.0).max(45.0);
    egui::Grid::new("audio_mixer")
        .spacing([12.0, 16.0])
        .show(ui, |ui| {
            ui.spacing_mut().slider_width = slider_width;
            for (label, channel, description) in [
                ("Master", &mut next.master, "All audio"),
                ("Background", &mut next.background, "Background music"),
                ("Effects", &mut next.effects, "Gameplay and combat sounds"),
                ("GUI", &mut next.gui, "Interface and title screen sounds"),
            ] {
                ui.label(
                    egui::RichText::new(label)
                        .font(theme::font(18.0))
                        .color(theme::GOLD),
                )
                .on_hover_text(description);
                let slider = ui.add(egui::Slider::new(&mut channel.percent, 0..=100).suffix("%"));
                dragging |= slider.dragged();
                ui.checkbox(&mut channel.muted, "Mute");
                ui.end_row();
            }
        });
    if *mixer != next {
        *mixer = next;
    }
    if !dragging && next != *saved {
        next.keep(*saved);
        *saved = next;
    }
}

/// The interface's scale in steps: buttons, since a slider would rescale under its own thumb.
fn interface_section(ui: &mut egui::Ui, chosen: &mut Scale, window: &WindowView) {
    theme::heading(ui, "Interface scale");
    let most = scale::most(window.physical);
    ui.horizontal(|ui| {
        let smaller = window.scale > scale::LEAST + scale::STEP / 2.0;
        if ui.add_enabled(smaller, egui::Button::new("−")).clicked() {
            chosen.step(-1, window.scale, window.physical);
        }
        ui.label(format!("{:.0}%", window.scale * 100.0));
        let larger = window.scale < most - scale::STEP / 2.0;
        if ui.add_enabled(larger, egui::Button::new("+")).clicked() {
            chosen.step(1, window.scale, window.physical);
        }
        if ui
            .add_enabled(chosen.chosen().is_some(), egui::Button::new("Automatic"))
            .clicked()
        {
            chosen.choose(None);
        }
    });
    ui.label(format!(
        "Up to {:.0}% fits this window.",
        (most * 100.0).round()
    ));
}

/// The window's mode, and its size in steps through the presets its monitor holds: the size is the window's own
/// while it is one, and the monitor's while it fills it.
fn display_section(ui: &mut egui::Ui, window: &WindowView) -> Option<display::Ask> {
    let mut ask = None;
    ui.horizontal(|ui| {
        for (fullscreen, label) in [(false, "Windowed"), (true, "Borderless fullscreen")] {
            if ui.radio(window.fullscreen == fullscreen, label).clicked()
                && window.fullscreen != fullscreen
            {
                ask = Some(display::Ask::Fullscreen(fullscreen));
            }
        }
    });
    ui.horizontal(|ui| {
        ui.label("Resolution");
        let step = |steps| {
            display::step(window.monitor, window.physical, steps).filter(|_| !window.fullscreen)
        };
        let (smaller, larger) = (step(-1), step(1));
        if ui
            .add_enabled(smaller.is_some(), egui::Button::new("−"))
            .clicked()
        {
            ask = smaller.map(display::Ask::Size);
        }
        ui.label(format!("{}x{}", window.physical[0], window.physical[1]));
        if ui
            .add_enabled(larger.is_some(), egui::Button::new("+"))
            .clicked()
        {
            ask = larger.map(display::Ask::Size);
        }
    });
    ask
}

/// The camera's field of view, kept once the slider is let go.
fn fov_section(ui: &mut egui::Ui, fov: &mut Fov) {
    let slider = egui::Slider::new(&mut fov.0, FOV_MIN..=FOV_MAX)
        .fixed_decimals(0)
        .suffix("°")
        .text("Field of view");
    let response = ui.add(slider);
    if response.drag_stopped() || (response.changed() && !response.dragged()) {
        fov.keep();
    }
}

pub(crate) struct Settings<'a> {
    pub tab: &'a mut Tab,
    pub scale: &'a mut Scale,
    pub mixer: &'a mut Mixer,
    pub saved: &'a mut Option<Mixer>,
    pub fov: &'a mut Fov,
    pub window: &'a WindowView,
    pub display_ask: &'a mut Option<display::Ask>,
}

impl Settings<'_> {
    /// The tabs and the one chosen, in a body as tall as the tallest of them so the window holds still.
    pub(super) fn show(&mut self, ui: &mut egui::Ui) {
        theme::tabs(ui, self.tab, Tab::ALL.into_iter());
        ui.add_space(2.0);
        ui.push_id(*self.tab, |ui| {
            ui.set_min_size(egui::vec2(ui.available_width(), TAB_HEIGHT));
            match *self.tab {
                Tab::Graphics => self.graphics(ui),
                Tab::Interface => interface_section(ui, self.scale, self.window),
                Tab::Controls => super::controls::section(ui),
                Tab::Sounds => sounds_section(ui, self.mixer, self.saved),
            }
        });
    }

    fn graphics(&mut self, ui: &mut egui::Ui) {
        if let Some(ask) = display_section(ui, self.window) {
            *self.display_ask = Some(ask);
        }
        fov_section(ui, self.fov);
    }
}

/// The settings over the fight: Save Game, Back to it, or Exit Game to the title screen.
pub(crate) fn window(
    ctx: &egui::Context,
    overlay: &mut Overlay,
    settings: &mut Settings<'_>,
    saves: &SaveSlots,
    moved: &mut Option<Move>,
) {
    if let Overlay::Slots(picker) = *overlay {
        slots::dialog(ctx, picker, overlay, saves, moved);
        return;
    }
    if *overlay != Overlay::Settings {
        return;
    }
    let (mut open, mut back, mut exit_game) = (true, false, false);
    theme::dialog(ctx, "Settings", &mut open, WIDTH, true, |ui| {
        settings.show(ui);
        let footer = theme::ROW_STEP + theme::FOOTER_HEIGHT + theme::BUTTON_HEIGHT;
        let (_, rect) = ui.allocate_space(egui::vec2(ui.available_width(), footer));
        let row = rect.with_max_y(rect.top() + theme::BUTTON_HEIGHT);
        if theme::button(ui, row, "Save Game", false, true) {
            *overlay = Overlay::Slots(Picker::new(Action::Save));
        }
        back = theme::button(
            ui,
            row.translate(egui::vec2(0.0, theme::ROW_STEP)),
            "Back",
            false,
            true,
        );
        exit_game = theme::footer_button(ui, rect, "Exit Game");
        let active = saves.active().number();
        let status = match saves.status {
            Status::Started => format!("Active slot  ·  {active}"),
            Status::Saved => format!("Last saved to Slot {active}"),
            Status::Failed(slot) => format!(
                "Save failed in Slot {}  ·  Active slot {active}",
                slot.number()
            ),
        };
        ui.painter().text(
            rect.right_bottom() - egui::vec2(0., 8.),
            egui::Align2::RIGHT_BOTTOM,
            status,
            theme::font(17.),
            theme::IVORY,
        );
    });
    if exit_game {
        *moved = Some(Move::ExitToTitleScreen);
    }
    if !open || back || exit_game {
        *overlay = Overlay::None;
    }
}
