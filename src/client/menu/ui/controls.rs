//! The controls, by keys and mouse and by pad: the same rows whichever is in the player's hands.

use egui;

use crate::input::actions::Action;

/// What it does, by keys and mouse, by pad.
type Row = (&'static str, &'static str, &'static str);

/// The fight is the keys' and the mouse's: the pad has the menus alone.
const WORLD: [Row; 8] = [
    ("Look", "Mouse", "—"),
    ("Move", "W A S D", "—"),
    ("Jump / hold to fly", "Space", "—"),
    ("Dash / boost", "Left Shift", "—"),
    ("Rip chest arm", "Left click", "—"),
    ("First person / shoulder", "Scroll in / out", "—"),
    ("Shoulder", "Q", "—"),
    ("Reset", "Enter", "—"),
];

/// The interface's rows: an action's prompts are the action's own.
const INTERFACE: [(&str, Action); 2] = [
    ("Back, then Settings", Action::Back),
    ("Settings", Action::Settings),
];

const WINDOWS: [Row; 3] = [
    ("Move the focus", "Tab / arrows", "D-pad / left stick"),
    ("Press", "Enter", "A"),
    ("Change tab", "Click", "L2 / R2"),
];

pub fn section(ui: &mut egui::Ui) {
    ui.spacing_mut().interact_size.y = 16.0;
    ui.columns(2, |columns| {
        group(&mut columns[0], "World", WORLD.iter().copied());
        let interface = INTERFACE
            .iter()
            .map(|&(what, action)| (what, action.key_name(), action.button().name()));
        group(&mut columns[1], "Interface", interface);
        columns[1].add_space(6.0);
        group(&mut columns[1], "Windows", WINDOWS.iter().copied());
    });
}

fn group(ui: &mut egui::Ui, heading: &str, rows: impl Iterator<Item = Row>) {
    super::theme::heading(ui, heading);
    egui::Grid::new(("controls", heading))
        .num_columns(3)
        .spacing([10.0, 3.0])
        .show(ui, |ui| {
            for (what, keys, pad) in rows {
                ui.colored_label(super::theme::MUTED, what);
                ui.label(keys);
                ui.label(pad);
                ui.end_row();
            }
        });
}
