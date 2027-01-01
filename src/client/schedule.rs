//! Shared execution sets, match lifecycle state, time dilation, and arena reset coordination.

use bevy::{
    input::common_conditions::input_just_pressed,
    prelude::*,
    window::{CursorGrabMode, CursorOptions},
};
use bevy_rapier3d::prelude::PhysicsSet;
use menu::{Screen, ui::Overlay};

/// Marker component for the primary 3D gameplay camera.
#[derive(Component)]
pub struct WorldCamera;

/// Ordered fixed-step simulation phases.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SimSet {
    RecordPoses,
    Movement,
    Ai,
}

/// Ordered per-frame presentation phases.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RenderSet {
    Reset,
    Sequence,
    Camera,
    Interpolate,
    Animate,
    Vfx,
    Audio,
    Hud,
}

/// High-level match lifecycle and time-dilation state.
#[derive(Resource, Default)]
pub struct MatchState {
    pub ripped: u32,
    pub active: bool,
    pub reset: bool,
}

/// Broadcast when the arena should reset (on entering `Screen::Playing` or pressing `Enter`).
#[derive(Message, Clone, Copy, Debug, Default)]
pub struct ResetArena;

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
                FixedUpdate,
                (SimSet::RecordPoses, SimSet::Movement, SimSet::Ai)
                    .chain()
                    .run_if(in_state(Screen::Playing))
                    .before(PhysicsSet::SyncBackend),
            )
            .configure_sets(
                Update,
                (
                    RenderSet::Reset,
                    RenderSet::Sequence,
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
            .add_systems(OnEnter(Screen::Playing), emit_reset)
            .add_systems(
                RunFixedMainLoop,
                (emit_reset.run_if(input_just_pressed(KeyCode::Enter)),)
                    .chain()
                    .run_if(fighting)
                    .in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop),
            )
            .add_systems(OnExit(Screen::Playing), emit_reset)
            .add_systems(
                RunFixedMainLoop,
                follow_menu_state
                    .before(crate::player::input::read_controls)
                    .in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop),
            )
            .add_systems(Update, reset_match_state.in_set(RenderSet::Reset));
    }
}

/// Draw the gameplay HUD on the world camera, beneath the egui menu overlay.
fn attach_ui_to_world_camera(mut commands: Commands, camera: Single<Entity, With<WorldCamera>>) {
    commands
        .entity(camera.into_inner())
        .insert(IsDefaultUiCamera);
}

fn emit_reset(mut writer: MessageWriter<ResetArena>) {
    writer.write(ResetArena);
}

fn reset_match_state(
    mut events: MessageReader<ResetArena>,
    mut match_state: ResMut<MatchState>,
    mut virtual_time: ResMut<Time<Virtual>>,
) {
    match_state.reset = false;
    if events.read().count() == 0 {
        return;
    }
    let active = match_state.active;
    *match_state = MatchState {
        active,
        reset: true,
        ..MatchState::default()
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
