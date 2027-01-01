use egui;

use super::theme;
use crate::version::Version;

pub(super) fn section(ui: &mut egui::Ui, version: Version) {
    ui.add_space(((ui.available_height() - 104.0) * 0.5).max(0.0));
    ui.vertical_centered(|ui| {
        ui.label(
            egui::RichText::new(crate::NAME)
                .font(theme::font(32.0))
                .color(theme::GOLD),
        );
        ui.label("Alien chest-arm combat.");
        ui.weak(format!("Version {}", version.number));
        ui.weak(format!("Build {}", version.build()));
    });
}
