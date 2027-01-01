//! Shared execution sets, match lifecycle state, time dilation, and arena reset coordination.

use bevy::{
    input::common_conditions::input_just_pressed,
    prelude::*,
    time::Real,
    window::{CursorGrabMode, CursorOptions},
};
use bevy_rapier3d::prelude::PhysicsSet;
use combat::MONSTER_COUNT;
use menu::{Screen, ui::Overlay};

/// Marker component for the primary 3D gameplay camera.
#[derive(Component)]
pub struct WorldCamera;

/// Ordered fixed-step simulation phases.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SimSet {
    RecordPoses,
    Targeting,
    Combat,
    Movement,
    Ai,
    PhysicsDrive,
    PostPhysics,
}

/// Ordered per-frame presentation phases.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RenderSet {
    Camera,
    Interpolate,
    Animate,
    Vfx,
    Audio,
    Hud,
}

/// High-level match lifecycle and time-dilation state.
#[derive(Resource)]
pub struct MatchState {
    pub remaining: usize,
    pub active: bool,
    pub hitstop: f32,
    pub rip_time_scale: f32,
}

impl Default for MatchState {
    fn default() -> Self {
        Self {
            remaining: usize::from(MONSTER_COUNT),
            active: false,
            hitstop: 0.,
            rip_time_scale: 1.0,
        }
    }
}

/// Request a brief impact freeze (`seconds` in real time).
#[derive(Message, Clone, Copy, Debug)]
pub struct HitstopRequest(pub f32);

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
            .add_message::<HitstopRequest>()
            .add_message::<ResetArena>()
            .configure_sets(
                FixedUpdate,
                (
                    SimSet::RecordPoses,
                    SimSet::Targeting,
                    SimSet::Combat,
                    SimSet::Movement,
                    SimSet::Ai,
                    SimSet::PhysicsDrive,
                )
                    .chain()
                    .run_if(in_state(Screen::Playing))
                    .before(PhysicsSet::SyncBackend),
            )
            .configure_sets(
                FixedUpdate,
                SimSet::PostPhysics
                    .run_if(in_state(Screen::Playing))
                    .after(PhysicsSet::Writeback),
            )
            .configure_sets(
                Update,
                (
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
                (
                    emit_reset.run_if(input_just_pressed(KeyCode::Enter)),
                    time_scale_tick,
                )
                    .chain()
                    .run_if(fighting)
                    .in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop),
            )
            .add_systems(Update, (follow_menu_state, reset_match_state).chain());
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
    if events.read().next().is_none() {
        return;
    }
    let active = match_state.active;
    *match_state = MatchState {
        active,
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

/// Apply impact hitstop and theatrical rip slow-motion to `Time<Virtual>` using real-time ticks.
fn time_scale_tick(
    real_time: Res<Time<Real>>,
    mut virtual_time: ResMut<Time<Virtual>>,
    mut match_state: ResMut<MatchState>,
    mut requests: MessageReader<HitstopRequest>,
) {
    for HitstopRequest(secs) in requests.read() {
        match_state.hitstop = match_state.hitstop.max(*secs);
    }
    let dt = real_time.into_inner().delta_secs().min(0.05);
    let desired = if match_state.hitstop > 0. {
        match_state.hitstop = (match_state.hitstop - dt).max(0.);
        if match_state.hitstop > 0. { 0.04 } else { 1.0 }
    } else {
        match_state.rip_time_scale
    };
    if (virtual_time.relative_speed() - desired).abs() > 0.005 {
        virtual_time.set_relative_speed(desired);
    }
}
