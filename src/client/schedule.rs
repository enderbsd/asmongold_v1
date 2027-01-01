//! Shared execution sets, match lifecycle state, arena-scoped cleanup, and reset coordination.

use bevy::{
    input::common_conditions::input_just_pressed,
    prelude::*,
    window::{CursorGrabMode, CursorOptions},
};
use bevy_rapier3d::prelude::PhysicsSet;
use menu::{
    Screen,
    save::{Saved, Start},
    ui::Overlay,
};

/// Marker component for the primary 3D gameplay camera.
#[derive(Component)]
pub struct WorldCamera;

/// Marker component for transient arena entities despawned automatically on `ResetArena`.
#[derive(Component)]
pub struct ArenaScoped;

/// Ordered input phases run before the fixed-step simulation loop.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InputSet {
    MenuSync,
    ReadControls,
}

/// Ordered fixed-step simulation phases.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SimSet {
    RecordPoses,
    Movement,
    Ai,
}

/// Ordered per-frame presentation and reaction phases.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RenderSet {
    Despawn,
    Reset,
    Sequence,
    Spawn,
    Camera,
    Interpolate,
    Animate,
    Vfx,
    Audio,
    Hud,
}

/// High-level match lifecycle state.
#[derive(Resource, Default)]
pub struct MatchState {
    pub ripped: u32,
    pub active: bool,
    pub reset: bool,
}

/// Broadcast when the arena should reset (on entering/exiting `Screen::Playing` or pressing `Enter`).
#[derive(Message, Clone, Copy, Debug, Default)]
pub struct ResetArena {
    /// The saved game the fight carries on from; a new game from the start where there is none.
    pub from: Option<Saved>,
}

/// True when the fight is on screen and no menu overlay covers it.
#[must_use]
pub fn fighting(screen: Res<State<Screen>>, overlay: Res<Overlay>) -> bool {
    *screen.into_inner().get() == Screen::Playing && *overlay.into_inner() == Overlay::None
}

pub struct SchedulePlugin;

impl Plugin for SchedulePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MatchState>()
            .add_message::<ResetArena>()
            .configure_sets(
                RunFixedMainLoop,
                (InputSet::MenuSync, InputSet::ReadControls)
                    .chain()
                    .in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop),
            )
            .configure_sets(
                FixedUpdate,
                (SimSet::RecordPoses, SimSet::Movement, SimSet::Ai)
                    .chain()
                    .run_if(in_state(Screen::Playing))
                    .before(PhysicsSet::SyncBackend),
            )
            .configure_sets(
                Update,
                (
                    RenderSet::Despawn,
                    RenderSet::Reset,
                    RenderSet::Sequence,
                    RenderSet::Spawn,
                    RenderSet::Camera,
                    RenderSet::Interpolate,
                    RenderSet::Animate,
                    RenderSet::Vfx,
                    RenderSet::Audio,
                    RenderSet::Hud,
                )
                    .chain(),
            )
            .add_systems(PostStartup, attach_ui_to_world_camera)
            .add_systems(OnEnter(Screen::Playing), start_fight)
            .add_systems(
                RunFixedMainLoop,
                emit_reset
                    .run_if(input_just_pressed(KeyCode::Enter))
                    .run_if(fighting)
                    .in_set(InputSet::MenuSync),
            )
            .add_systems(OnExit(Screen::Playing), emit_reset)
            .add_systems(
                RunFixedMainLoop,
                follow_menu_state.in_set(InputSet::MenuSync),
            )
            .add_systems(
                Update,
                (
                    despawn_arena_scoped.in_set(RenderSet::Despawn),
                    reset_match_state.in_set(RenderSet::Reset),
                ),
            );
    }
}

/// Draw the gameplay HUD on the world camera, beneath the egui menu overlay.
fn attach_ui_to_world_camera(mut commands: Commands, camera: Single<Entity, With<WorldCamera>>) {
    commands
        .entity(camera.into_inner())
        .insert(IsDefaultUiCamera);
}

/// The fight the title screen asked for: a saved game once, or a new one.
fn start_fight(mut start: ResMut<Start>, mut writer: MessageWriter<ResetArena>) {
    writer.write(ResetArena {
        from: start.0.take(),
    });
}

fn emit_reset(mut writer: MessageWriter<ResetArena>) {
    writer.write(ResetArena::default());
}

fn despawn_arena_scoped(
    mut commands: Commands,
    mut events: MessageReader<ResetArena>,
    scoped: Query<Entity, With<ArenaScoped>>,
) {
    if events.read().count() == 0 {
        return;
    }
    for entity in &scoped {
        commands.entity(entity).despawn();
    }
}

fn reset_match_state(
    mut events: MessageReader<ResetArena>,
    mut match_state: ResMut<MatchState>,
    mut virtual_time: ResMut<Time<Virtual>>,
) {
    match_state.reset = false;
    let Some(reset) = events.read().last() else {
        return;
    };
    let active = match_state.active;
    *match_state = MatchState {
        ripped: reset.from.map_or(0, |saved| saved.ripped),
        active,
        reset: true,
    };
    virtual_time.set_relative_speed(1.0);
}

/// Sync world camera visibility, cursor grab, and virtual time with `Screen` and `Overlay`.
fn follow_menu_state(
    (screen, overlay): (Res<State<Screen>>, Res<Overlay>),
    mut followed: Local<Option<(Screen, Overlay)>>,
    mut match_state: ResMut<MatchState>,
    mut virtual_time: ResMut<Time<Virtual>>,
    mut cursor: Single<&mut CursorOptions>,
    mut camera: Single<&mut Camera, With<WorldCamera>>,
) {
    let shown = (*screen.into_inner().get(), *overlay.into_inner());
    if *followed == Some(shown) {
        return;
    }
    *followed = Some(shown);
    let up = shown.0 == Screen::Playing;
    let on = up && shown.1 == Overlay::None;
    camera.is_active = up;
    match_state.active = on;
    cursor.visible = !on;
    cursor.grab_mode = if on {
        CursorGrabMode::Locked
    } else {
        CursorGrabMode::None
    };
    if on {
        virtual_time.unpause();
    } else {
        virtual_time.pause();
    }
}
