//! Whose the pad is: the world's, or the topmost window's, where it moves the focus among the window's widgets.
//! The frame's facts are kept on the context for the widgets that need them (tabs), so none is passed down.

use egui::{Context, LayerId, Ui};

use super::Overlay;
use crate::Screen;
use crate::input::actions::{Action, Actions, Device};

/// What holds the pad's focus: the world, or the topmost of what is open over it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Scope {
    #[default]
    World,
    /// The title screen and its pages.
    Title,
    /// Settings over the world.
    Dialog,
}

#[must_use]
pub fn scope(screen: Screen, overlay: Overlay) -> Scope {
    if screen == Screen::Title {
        Scope::Title
    } else if overlay != Overlay::None {
        Scope::Dialog
    } else {
        Scope::World
    }
}

/// The frame's facts.
#[derive(Clone, Copy, Debug, Default)]
pub struct Frame {
    pub scope: Scope,
    pub device: Device,
    pub actions: Actions,
    /// The layer of the scope's window, once it has claimed it this frame.
    layer: Option<LayerId>,
}

impl Frame {
    #[must_use]
    pub fn new(scope: Scope, device: Device, actions: Actions) -> Self {
        Self {
            scope,
            device,
            actions,
            layer: None,
        }
    }
}

fn id() -> egui::Id {
    egui::Id::new("focus frame")
}

fn get(ctx: &Context) -> Frame {
    ctx.data(|data| data.get_temp(id())).unwrap_or_default()
}

/// Starts the frame's interface: with the pad in hand, a window's first widget takes the focus when none has it,
/// and the world takes it from whatever had it.
pub(crate) fn begin(ctx: &Context, frame: Frame) {
    ctx.data_mut(|data| data.insert_temp(id(), frame));
    if frame.device != Device::Pad {
        return;
    }
    let focused = ctx.memory(egui::Memory::focused);
    match (frame.scope, focused) {
        (Scope::World, Some(widget)) => ctx.memory_mut(|memory| memory.surrender_focus(widget)),
        (Scope::World, None) | (_, Some(_)) => {}
        (_, None) => ctx.memory_mut(|memory| memory.move_focus(egui::FocusDirection::Next)),
    }
}

/// The window drawing `ui` is `scope`'s: while that is the frame's scope it holds the focus, and with the pad in
/// hand the focus stays within it.
pub(super) fn claim(ui: &Ui, scope: Scope) {
    claim_layer(ui.ctx(), ui.layer_id(), scope);
}

pub(super) fn claim_layer(ctx: &Context, layer: LayerId, scope: Scope) {
    let mut frame = get(ctx);
    if frame.scope != scope {
        return;
    }
    frame.layer = Some(layer);
    ctx.data_mut(|data| data.insert_temp(id(), frame));
    if frame.device == Device::Pad {
        ctx.memory_mut(|memory| memory.set_modal_layer(layer));
    }
}

/// Whether `action` was asked of the window drawing `ui`: it was asked, and the window holds the focus.
pub(super) fn asked(ui: &Ui, action: Action) -> bool {
    let frame = get(ui.ctx());
    frame.layer == Some(ui.layer_id()) && frame.actions.just(action)
}
