//! The title screen and the settings, as hexsaga has them: egui over the game, a title screen with its art
//! and music, the settings as a page of it and as a dialog over the fight, all of it by keys, mouse or pad.

#![forbid(unsafe_code)]

pub mod audio;
pub mod display;
pub mod fov;
pub mod input;
pub mod placement;
pub mod save;
pub mod settings;
pub mod ui;
pub mod version;

use bevy::app::AppExit;
use bevy::camera::{ClearColorConfig, Hdr};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::prelude::*;
use bevy::window::{Monitor, MonitorSelection, PrimaryWindow, WindowMode, WindowPosition};
use bevy_egui::{
    EguiContext, EguiContexts, EguiGlobalSettings, EguiInput, EguiPlugin, EguiPostUpdateSet,
    EguiPreUpdateSet, EguiPrimaryContextPass, PrimaryEguiContext,
};

use audio::Mixer;
use fov::Fov;
use input::Input;
use input::actions::{Action, Device};
use input::device::Pads;
use placement::Kept;
use save::{SaveGame, SavedGame, Start};
use ui::focus::{self, Scope};
use ui::scale::Scale;
use ui::settings::Tab;
use ui::title_screen::Art;
use ui::{Overlay, settings_toggled};
use version::Version;

/// The game's name, as the window and the title screen give it.
pub const NAME: &str = "SuperMa'am";

/// Which screen is up: the title screen, or the fight.
#[derive(States, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Screen {
    #[default]
    Title,
    Playing,
}

/// The window as the settings show it.
#[derive(Clone, Copy, Debug)]
pub struct WindowView {
    pub physical: [u32; 2],
    /// The pixels of the monitor the window is on, where that is known: the window's own otherwise.
    pub monitor: [u32; 2],
    /// The interface's scale: physical pixels to a point.
    pub scale: f32,
    pub fullscreen: bool,
}

/// What the player asked of the game this frame, from the title screen or the settings: one click, one move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Move {
    NewGame,
    Continue,
    Save,
    Quit,
    ExitToTitleScreen,
}

/// What the interface keeps between frames.
#[derive(Resource, Default)]
struct Shell {
    tab: Tab,
    /// The mixer as last kept: kept again once a slider is let go.
    saved: Option<Mixer>,
    display_ask: Option<display::Ask>,
    art: Option<Art>,
}

/// The title screen and the settings, for the game of this version.
pub struct MenuPlugin {
    pub version: Version,
}

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(EguiGlobalSettings {
            auto_create_primary_context: false,
            ..default()
        })
        .add_plugins(EguiPlugin::default())
        .init_state::<Screen>()
        .insert_resource(self.version)
        .insert_resource(Mixer::load())
        .insert_resource(Scale::load())
        .insert_resource(Fov::load())
        .insert_resource(Kept::load())
        .insert_resource(Pads::open())
        .insert_resource(SavedGame(save::load()))
        .init_resource::<Start>()
        .add_message::<SaveGame>()
        .init_resource::<Overlay>()
        .init_resource::<Input>()
        .init_resource::<Shell>()
        .add_systems(Startup, (camera, audio::setup))
        .add_systems(PostStartup, theme)
        .add_systems(
            PreUpdate,
            (input::read, back, pad_keys)
                .chain()
                .after(EguiPreUpdateSet::ProcessInput)
                .before(EguiPreUpdateSet::BeginPass),
        )
        .add_systems(Update, (window, audio::music))
        .add_systems(EguiPrimaryContextPass, draw)
        .add_systems(
            PostUpdate,
            audio::click.after(EguiPostUpdateSet::ProcessOutput),
        )
        .add_systems(
            OnEnter(Screen::Title),
            clear(ClearColorConfig::Custom(Color::BLACK)),
        )
        .add_systems(OnEnter(Screen::Playing), clear(ClearColorConfig::None));
    }
}

/// The camera the interface is drawn by, over the world's.
#[derive(Component)]
struct InterfaceCamera;

fn camera(mut commands: Commands) {
    commands.spawn((
        InterfaceCamera,
        Hdr,
        Tonemapping::None,
        Camera2d,
        Camera {
            order: 1,
            clear_color: ClearColorConfig::Custom(Color::BLACK),
            ..default()
        },
        // As the world's camera has it: cameras on one window share its texture only where they agree.
        Msaa::Off,
        PrimaryEguiContext,
    ));
}

/// What the interface camera clears to: black behind the title screen, nothing over the fight.
fn clear(to: ClearColorConfig) -> impl Fn(Single<&mut Camera, With<InterfaceCamera>>) {
    move |mut camera| camera.clear_color = to
}

fn theme(mut context: Single<&mut EguiContext, With<PrimaryEguiContext>>) {
    ui::install_theme(context.get_mut());
}

/// Back and Settings open the settings, or close whatever is open.
fn back(input: Res<Input>, mut overlay: ResMut<Overlay>) {
    let actions = input.into_inner().actions;
    if actions.just(Action::Back) || actions.just(Action::Settings) {
        *overlay = settings_toggled(*overlay);
    }
}

/// The pad's steps and presses as the keys egui moves its focus and presses by, while a window holds the pad.
fn pad_keys(
    input: Res<Input>,
    (screen, overlay): (Res<State<Screen>>, Res<Overlay>),
    mut context: Single<(&mut EguiContext, &mut EguiInput), With<PrimaryEguiContext>>,
) {
    let input = input.into_inner();
    let scope = focus::scope(*screen.into_inner().get(), *overlay.into_inner());
    if input.device != Device::Pad || scope == Scope::World {
        return;
    }
    let (ctx, raw) = &mut *context;
    let typing = ctx.get_mut().text_edit_focused();
    let shift = egui::Modifiers::SHIFT;
    let none = egui::Modifiers::NONE;
    let keys = [
        (Action::FocusUp, egui::Key::ArrowUp, (egui::Key::Tab, shift)),
        (
            Action::FocusDown,
            egui::Key::ArrowDown,
            (egui::Key::Tab, none),
        ),
        (
            Action::FocusLeft,
            egui::Key::ArrowLeft,
            (egui::Key::ArrowLeft, none),
        ),
        (
            Action::FocusRight,
            egui::Key::ArrowRight,
            (egui::Key::ArrowRight, none),
        ),
        (Action::Confirm, egui::Key::Enter, (egui::Key::Enter, none)),
    ];
    for (action, key, typed) in keys {
        if !input.actions.just(action) {
            continue;
        }
        let (key, modifiers) = if typing { typed } else { (key, none) };
        for pressed in [true, false] {
            raw.0.events.push(egui::Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers,
            });
        }
    }
}

/// The monitor the window's middle is on.
fn monitor_of<'a>(window: &Window, monitors: &'a [(Entity, &'a Monitor)]) -> Option<&'a Monitor> {
    let WindowPosition::At(corner) = window.position else {
        return None;
    };
    let middle = corner + (window.physical_size() / 2).as_ivec2();
    monitors
        .iter()
        .map(|(_, monitor)| *monitor)
        .find(|monitor| {
            let far = monitor.physical_position + monitor.physical_size().as_ivec2();
            middle.cmpge(monitor.physical_position).all() && middle.cmplt(far).all()
        })
}

/// The interface's zoom on `window`: the scale the setting asks, over the system's.
fn zoom(scale: Scale, window: &Window) -> f32 {
    let system = window.scale_factor();
    let size = window.physical_size();
    scale.effective(system, [size.x, size.y]) / system
}

fn view(window: &Window, monitors: &[(Entity, &Monitor)], scale: Scale) -> WindowView {
    let size = window.physical_size();
    let physical = [size.x.max(1), size.y.max(1)];
    let monitor = monitor_of(window, monitors).map_or(physical, |monitor| {
        [monitor.physical_width, monitor.physical_height]
    });
    WindowView {
        physical,
        monitor,
        scale: zoom(scale, window) * window.scale_factor(),
        fullscreen: window.mode != WindowMode::Windowed,
    }
}

/// Does what the settings asked of `window`: a size is given where the window is, or as near it as keeps the
/// window on its monitor.
fn ask_of(window: &mut Window, monitors: &[(Entity, &Monitor)], ask: display::Ask) {
    match ask {
        display::Ask::Fullscreen(on) => {
            window.mode = if on {
                WindowMode::BorderlessFullscreen(MonitorSelection::Current)
            } else {
                WindowMode::Windowed
            };
        }
        display::Ask::Size(size) => {
            // A maximized window keeps the size its window manager gave it.
            window.set_maximized(false);
            let (WindowPosition::At(at), Some(monitor)) =
                (window.position, monitor_of(window, monitors))
            else {
                window.resolution.set_physical_resolution(size[0], size[1]);
                return;
            };
            let to = display::within(
                at.into(),
                size,
                monitor.physical_position.into(),
                [monitor.physical_width, monitor.physical_height],
            );
            window.resolution.set_physical_resolution(size[0], size[1]);
            if to != <[i32; 2]>::from(at) {
                window.position = WindowPosition::At(to.into());
            }
        }
    }
}

/// The window as the settings and the kept placement ask, and the interface at the scale chosen.
fn window(
    mut window: Single<&mut Window, With<PrimaryWindow>>,
    monitors: Query<(Entity, &Monitor)>,
    (mut shell, mut kept, scale): (ResMut<Shell>, ResMut<Kept>, Res<Scale>),
    mut ui_scale: ResMut<UiScale>,
) {
    let monitors: Vec<(Entity, &Monitor)> = monitors.iter().collect();
    if let Some(ask) = shell.display_ask.take() {
        ask_of(&mut window, &monitors, ask);
    }
    kept.update(&mut window, &monitors);
    let zoom = zoom(*scale, &window);
    if (ui_scale.0 - zoom).abs() > f32::EPSILON {
        ui_scale.0 = zoom;
    }
}

/// The interface for the frame: the title screen, or the settings over the fight.
#[expect(
    clippy::too_many_arguments,
    reason = "a Bevy system: each argument is what it reads"
)]
fn draw(
    mut contexts: EguiContexts,
    (screen, mut next): (Res<State<Screen>>, ResMut<NextState<Screen>>),
    (mut overlay, mut shell): (ResMut<Overlay>, ResMut<Shell>),
    (mut mixer, mut scale, mut fov): (ResMut<Mixer>, ResMut<Scale>, ResMut<Fov>),
    (input, version): (Res<Input>, Res<Version>),
    (saved, mut start): (Res<SavedGame>, ResMut<Start>),
    window: Single<&Window, With<PrimaryWindow>>,
    monitors: Query<(Entity, &Monitor)>,
    (mut exit, mut save): (MessageWriter<AppExit>, MessageWriter<SaveGame>),
) -> Result {
    let (input, version) = (input.into_inner(), *version.into_inner());
    let window = window.into_inner();
    let ctx = contexts.ctx_mut()?;
    let monitors: Vec<(Entity, &Monitor)> = monitors.iter().collect();
    let view = view(window, &monitors, *scale);
    ctx.set_zoom_factor(zoom(*scale, window));
    let screen = *screen.get();
    let (mut shown, mut mix, mut chosen, mut field) = (*overlay, *mixer, *scale, *fov);
    focus::begin(
        ctx,
        focus::Frame::new(focus::scope(screen, shown), input.device, input.actions),
    );
    let mut moved = None;
    let shell = &mut *shell;
    let mut settings = ui::settings::Settings {
        tab: &mut shell.tab,
        scale: &mut chosen,
        mixer: &mut mix,
        saved: &mut shell.saved,
        fov: &mut field,
        window: &view,
        display_ask: &mut shell.display_ask,
    };
    match screen {
        Screen::Title => ui::title_screen::window(
            ctx,
            &mut shell.art,
            (&mut shown, version, saved.0.is_some()),
            &mut moved,
            &mut settings,
        ),
        Screen::Playing => ui::settings::window(ctx, &mut shown, &mut settings, &mut moved),
    }
    match moved {
        Some(play @ (Move::NewGame | Move::Continue)) => {
            start.0 = if play == Move::Continue {
                saved.0
            } else {
                None
            };
            next.set(Screen::Playing);
            shown = Overlay::None;
        }
        Some(Move::Save) => {
            save.write(SaveGame);
        }
        Some(Move::ExitToTitleScreen) => next.set(Screen::Title),
        Some(Move::Quit) => {
            exit.write(AppExit::Success);
        }
        None => {}
    }
    overlay.set_if_neq(shown);
    mixer.set_if_neq(mix);
    scale.set_if_neq(chosen);
    fov.set_if_neq(field);
    Ok(())
}
