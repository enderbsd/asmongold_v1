//! Shared slot picker for the title screen and the paused game.
use super::{Overlay, theme};
use crate::{
    Move,
    save::{Entry, SaveSlots, Slot},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Continue,
    New,
    Save,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Picker {
    action: Action,
    confirm: Option<Slot>,
}

impl Picker {
    #[must_use]
    pub const fn new(action: Action) -> Self {
        Self {
            action,
            confirm: None,
        }
    }

    pub(super) fn title(self) -> &'static str {
        if self.confirm.is_some() {
            return "Replace saved game?";
        }
        match self.action {
            Action::Continue => "Continue",
            Action::New => "New Game",
            Action::Save => "Save Game",
        }
    }

    pub(super) fn back(self) -> Overlay {
        match (self.confirm, self.action) {
            (Some(_), action) => Overlay::Slots(Self::new(action)),
            (None, Action::Save) => Overlay::Settings,
            (None, _) => Overlay::None,
        }
    }

    pub(super) fn show(
        self,
        ui: &mut egui::Ui,
        slots: &SaveSlots,
        overlay: &mut Overlay,
        moved: &mut Option<Move>,
    ) {
        if let Some(slot) = self.confirm {
            ui.vertical_centered(|ui| {
                ui.label(format!(
                    "Slot {} will lose its current progress.",
                    slot.number()
                ));
            });
            if button(ui, "Cancel", true) {
                *overlay = self.back();
            }
            if button(ui, &format!("Replace Slot {}", slot.number()), true) {
                *moved = self.choose(slot, slots, overlay);
            }
            return;
        }
        for slot in Slot::ALL {
            let entry = slots.entry(slot);
            let summary = match entry {
                Entry::Empty => "Empty".into(),
                Entry::Unreadable => "Unreadable".into(),
                Entry::Ready(saved) => match saved.ripped {
                    1 => "1 arm ripped".into(),
                    count => format!("{count} arms ripped"),
                },
            };
            let active = if self.action == Action::Save && slots.active() == slot {
                "    ·    Active"
            } else {
                ""
            };
            let label = format!("Slot {}    ·    {summary}{active}", slot.number());
            let enabled = self.action != Action::Continue || matches!(entry, Entry::Ready(_));
            if button(ui, &label, enabled) {
                *moved = self.choose(slot, slots, overlay);
            }
        }
    }

    fn choose(self, slot: Slot, slots: &SaveSlots, overlay: &mut Overlay) -> Option<Move> {
        let entry = slots.entry(slot);
        if self.action == Action::Continue {
            return match entry {
                Entry::Ready(saved) => Some(Move::Play(slot, Some(saved))),
                Entry::Empty | Entry::Unreadable => None,
            };
        }
        let active = self.action == Action::Save && slots.active() == slot;
        if self.confirm != Some(slot) && entry != Entry::Empty && !active {
            *overlay = Overlay::Slots(Self {
                confirm: Some(slot),
                ..self
            });
            return None;
        }
        Some(if self.action == Action::Save {
            Move::Save(slot)
        } else {
            Move::Play(slot, None)
        })
    }
}

fn button(ui: &mut egui::Ui, text: &str, enabled: bool) -> bool {
    let (_, rect) = ui.allocate_space(egui::vec2(ui.available_width(), 40.0));
    theme::button(ui, rect, text, false, enabled)
}

pub(super) fn dialog(
    ctx: &egui::Context,
    picker: Picker,
    overlay: &mut Overlay,
    slots: &SaveSlots,
    moved: &mut Option<Move>,
) {
    let mut open = true;
    theme::dialog(ctx, picker.title(), &mut open, 380.0, false, |ui| {
        picker.show(ui, slots, overlay, moved);
        if picker.confirm.is_none() {
            ui.label("Future autosaves will use the selected slot.");
            let (_, rect) =
                ui.allocate_space(egui::vec2(ui.available_width(), theme::FOOTER_HEIGHT));
            if theme::footer_button(ui, rect, "Back") {
                *overlay = picker.back();
            }
        }
    });
    if !open {
        *overlay = picker.back();
    }
}
