#![forbid(unsafe_code)]
#![cfg_attr(windows, windows_subsystem = "windows")]

mod arm;
mod audio;
mod hud;
mod monster;
mod scene;

use arm::{ArmSegment, RipState};
use bevy::{
    audio::AddAudioSource,
    input::{common_conditions::input_just_pressed, mouse::AccumulatedMouseMotion},
    prelude::*,
    time::Real,
    window::{CursorGrabMode, CursorOptions},
};
use bevy_rapier3d::prelude::*;
use combat::{
    ComboState, DASH_INVULN, DashState, HZ, HitCounter, MONSTER_COUNT, RipPhase, STEP, SwingPose,
    rip_phase, rip_time_scale,
};
use menu::fov::Fov;
use menu::ui::Overlay;
use menu::ui::scale::MIN_POINTS;
use menu::version::Version;
use menu::{MenuPlugin, NAME, Screen};
use monster::{ArmTarget, Monster};
use scene::{
    Burst, Debris, GROUP_MONSTER, GROUP_PLAYER, GROUP_WORLD, SAND, ShockwaveRing, ShockwaveShard,
    TrailSegment,
};

const START: Vec3 = Vec3::new(0., 0.96, 0.);
const EYES: f32 = 0.69;

#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub enum Sight {
    World,
}

#[derive(Default)]
pub struct Actions(u8);

impl Actions {
    const JUMP: u8 = 1 << 0;
    const DASH: u8 = 1 << 1;
    const LMB_PRESS: u8 = 1 << 2;
    const LMB_HELD: u8 = 1 << 3;
    const RMB_PRESS: u8 = 1 << 4;

    fn set(&mut self, bit: u8, active: bool) {
        if active {
            self.0 |= bit;
        } else {
            self.0 &= !bit;
        }
    }

    fn take(&mut self, bit: u8) -> bool {
        let was = (self.0 & bit) != 0;
        self.0 &= !bit;
        was
    }

    pub fn take_jump(&mut self) -> bool {
        self.take(Self::JUMP)
    }

    pub fn take_dash(&mut self) -> bool {
        self.take(Self::DASH)
    }

    pub fn take_lmb(&mut self) -> bool {
        self.take(Self::LMB_PRESS)
    }

    pub fn take_rmb(&mut self) -> bool {
        self.take(Self::RMB_PRESS)
    }

    #[must_use]
    pub const fn lmb_held(&self) -> bool {
        (self.0 & Self::LMB_HELD) != 0
    }
}

#[derive(Resource)]
pub struct Session {
    pub remaining: usize,
    pub active: bool,
    pub yaw: f32,
    pub pitch: f32,
    pub actions: Actions,
    pub speed: Vec3,
    pub lunge_vel: Vec3,
    pub player_knockback: Vec3,
    pub previous: Vec3,
    pub stride: f32,
    pub first_person: bool,
    pub left_shoulder: bool,
    pub dash: DashState,
    pub invuln_timer: f32,
    pub combo: ComboState,
    pub hit_counter: HitCounter,
    pub swing_pose: SwingPose,
    pub rip: Option<RipState>,
    pub held_arm: Option<(Entity, Entity)>,
    pub prev_grip_target: Option<Vec3>,
    pub targeted_monster: Option<Entity>,
    pub targeted_loose_arm: Option<Entity>,
    pub hitstop: f32,
    pub shake_offset: Vec3,
    pub shake_vel: Vec3,
    pub fov_boost: f32,
    pub callout: &'static str,
    pub callout_timer: f32,
}

impl Session {
    fn fresh() -> Self {
        Self {
            remaining: usize::from(MONSTER_COUNT),
            active: false,
            yaw: 0.,
            pitch: 0.,
            actions: Actions::default(),
            speed: Vec3::ZERO,
            lunge_vel: Vec3::ZERO,
            player_knockback: Vec3::ZERO,
            previous: START,
            stride: 0.,
            first_person: false,
            left_shoulder: false,
            dash: DashState::default(),
            invuln_timer: 0.,
            combo: ComboState::default(),
            hit_counter: HitCounter::default(),
            swing_pose: SwingPose::guard(),
            rip: None,
            held_arm: None,
            prev_grip_target: None,
            targeted_monster: None,
            targeted_loose_arm: None,
            hitstop: 0.,
            shake_offset: Vec3::ZERO,
            shake_vel: Vec3::ZERO,
            fov_boost: 0.,
            callout: "",
            callout_timer: 0.,
        }
    }

    #[must_use]
    pub fn facing(&self) -> Quat {
        Quat::from_rotation_y(self.yaw)
    }

    #[must_use]
    pub const fn is_invulnerable(&self) -> bool {
        self.rip.is_some() || self.invuln_timer > 0.
    }

    pub fn trigger_hitstop(&mut self, seconds: f32) {
        self.hitstop = self.hitstop.max(seconds);
    }

    pub fn kick_camera(&mut self, dir: Vec3, strength: f32, fov_deg: f32) {
        self.shake_vel += dir * (strength * 18.) + Vec3::Y * (strength * 4.);
        self.fov_boost = (self.fov_boost + fov_deg).min(11.0);
    }

    pub fn set_callout(&mut self, text: &'static str, duration: f32) {
        self.callout = text;
        self.callout_timer = duration;
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: NAME.into(),
                resolution: (1280, 720).into(),
                // The fewest pixels that hold the interface's fewest points.
                resize_constraints: WindowResizeConstraints {
                    min_width: MIN_POINTS.0,
                    min_height: MIN_POINTS.1,
                    ..default()
                },
                ..default()
            }),
            ..default()
        }))
        .add_plugins(MenuPlugin {
            version: Version {
                number: env!("CARGO_PKG_VERSION"),
                build: None,
            },
        })
        .add_audio_source::<audio::Effect>()
        .add_plugins(RapierPhysicsPlugin::<NoUserData>::default().in_fixed_schedule())
        .insert_resource(Time::<Fixed>::from_hz(f64::from(HZ)))
        .insert_resource(TimestepMode::Fixed {
            dt: STEP,
            substeps: 4,
        })
        .insert_resource(ClearColor(Color::srgb_u8(110, 192, 221)))
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb_u8(208, 230, 255),
            brightness: 440.,
            ..default()
        })
        .insert_resource(Session::fresh())
        .add_systems(Startup, (player, scene::build, hud::setup, audio::setup))
        .add_systems(PostStartup, hud_on_world)
        .add_systems(OnEnter(Screen::Playing), restart)
        .add_systems(
            RunFixedMainLoop,
            (
                restart.run_if(input_just_pressed(KeyCode::Enter)),
                controls,
                hitstop_tick,
            )
                .chain()
                .run_if(fighting)
                .in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop),
        )
        .add_systems(
            Update,
            (
                follow,
                audio::follow_mixer.run_if(resource_changed::<menu::audio::Mixer>),
                hud::hide.run_if(in_state(Screen::Title)),
            ),
        )
        .add_systems(
            FixedUpdate,
            (
                scene::record_prev_poses,
                arm::update_targets,
                arm::combat_step,
                walk,
                monster::ai_step,
                arm::drive_wielded_arm,
            )
                .chain()
                .before(PhysicsSet::SyncBackend),
        )
        .add_systems(
            FixedUpdate,
            (
                arm::resolve_arm_impacts,
                arm::spawn_claw_trails,
                monster::domino_collisions,
                arm::cleanup_arm_targets,
            )
                .chain()
                .after(PhysicsSet::Writeback),
        )
        .add_systems(
            Update,
            (
                aim,
                scene::interpolate_visuals,
                scene::fighter::animate,
                monster::animate_monsters,
                scene::particles,
                scene::update_vfx,
                hud::update.run_if(in_state(Screen::Playing)),
            )
                .chain(),
        )
        .run();
}

fn player(mut commands: Commands) {
    commands.spawn((
        Player,
        Transform::from_translation(START),
        RigidBody::KinematicPositionBased,
        Collider::capsule_y(0.56, 0.38),
        CollisionGroups::new(GROUP_PLAYER, GROUP_WORLD | GROUP_MONSTER),
        KinematicCharacterController {
            offset: CharacterLength::Absolute(0.01),
            snap_to_ground: Some(CharacterLength::Absolute(0.24)),
            filter_groups: Some(CollisionGroups::new(
                GROUP_PLAYER,
                GROUP_WORLD | GROUP_MONSTER,
            )),
            ..default()
        },
    ));
}

fn controls(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    mut session: ResMut<Session>,
    window: Single<&Window>,
    mut cursor: Single<&mut CursorOptions>,
) {
    let keys = keys.into_inner();
    let mouse = mouse.into_inner();
    let motion = motion.into_inner();
    let lmb = mouse.just_pressed(MouseButton::Left);
    let rmb = mouse.just_pressed(MouseButton::Right);
    if !window.into_inner().focused {
        session.active = false;
        session.actions = Actions::default();
        cursor.visible = true;
        cursor.grab_mode = CursorGrabMode::None;
        return;
    }
    if keys.just_pressed(KeyCode::KeyV) {
        session.first_person = !session.first_person;
    }
    if keys.just_pressed(KeyCode::KeyQ) {
        session.left_shoulder = !session.left_shoulder;
    }
    if session.active {
        session.yaw -= motion.delta.x * 0.0023;
        session.pitch = (session.pitch - motion.delta.y * 0.0023).clamp(-1.18, 1.18);
        if keys.just_pressed(KeyCode::Space) {
            session.actions.set(Actions::JUMP, true);
        }
        if keys.just_pressed(KeyCode::ShiftLeft) {
            session.actions.set(Actions::DASH, true);
        }
        if lmb {
            session.actions.set(Actions::LMB_PRESS, true);
        }
        session
            .actions
            .set(Actions::LMB_HELD, mouse.pressed(MouseButton::Left));
        if rmb {
            session.actions.set(Actions::RMB_PRESS, true);
        }
    } else if lmb {
        session.active = true;
        cursor.visible = false;
        cursor.grab_mode = CursorGrabMode::Locked;
    }
}

fn hitstop_tick(
    real_time: Res<Time<Real>>,
    mut virtual_time: ResMut<Time<Virtual>>,
    mut session: ResMut<Session>,
) {
    let dt = real_time.into_inner().delta_secs().min(0.05);
    session.callout_timer = (session.callout_timer - dt).max(0.);
    session.invuln_timer = (session.invuln_timer - dt).max(0.);
    if session.active {
        session.hit_counter.step(dt);
    }

    let accel = -170. * session.shake_offset - 20. * session.shake_vel;
    session.shake_vel += accel * dt;
    let shake_vel = session.shake_vel;
    session.shake_offset += shake_vel * dt;
    session.fov_boost = (session.fov_boost - dt * 26.).max(0.);

    let desired_speed = if session.hitstop > 0. {
        session.hitstop = (session.hitstop - dt).max(0.);
        if session.hitstop > 0. { 0.04 } else { 1.0 }
    } else if let Some(rip) = session.rip {
        rip_time_scale(rip.progress)
    } else {
        1.0
    };
    if (virtual_time.relative_speed() - desired_speed).abs() > 0.005 {
        virtual_time.set_relative_speed(desired_speed);
    }
}

fn walk(
    mut commands: Commands,
    mut session: ResMut<Session>,
    keys: Res<ButtonInput<KeyCode>>,
    sounds: Res<audio::Sounds>,
    body: Single<
        (
            &Transform,
            &mut KinematicCharacterController,
            Option<&KinematicCharacterControllerOutput>,
        ),
        With<Player>,
    >,
) {
    let (pose, mut controller, contact) = body.into_inner();
    session.previous = pose.translation;
    if !session.active {
        return;
    }
    let grounded = contact.is_some_and(|state| state.grounded);
    let keys = keys.into_inner();
    let axis = |a, b| f32::from(u8::from(keys.pressed(a))) - f32::from(u8::from(keys.pressed(b)));
    let input = Vec3::new(
        axis(KeyCode::KeyD, KeyCode::KeyA),
        0.,
        axis(KeyCode::KeyS, KeyCode::KeyW),
    );
    let move_dir = session.facing() * input.normalize_or_zero();

    // GoW Evade-Cancel: Shift immediately cancels swing recovery with brief i-frames + dust puff!
    if session.actions.take_dash() && session.rip.is_none() {
        let dash_dir = if move_dir.length_squared() > 0.01 {
            move_dir.xz()
        } else {
            (session.facing() * Vec3::NEG_Z).xz()
        };
        if session.dash.trigger(dash_dir) {
            session.combo.cancel();
            session.swing_pose = SwingPose::guard();
            session.invuln_timer = DASH_INVULN;
            session.fov_boost = (session.fov_boost + 4.5).min(11.0);
            audio::play_varied(&mut commands, &sounds.into_inner().dash, 0.96, 0.92);
            commands.spawn(Burst {
                at: pose.translation.with_y(0.14),
                normal: Vec3::new(-dash_dir.x, 0.45, -dash_dir.y).normalize(),
                color: SAND,
                count: 8,
                speed: 5.5,
            });
        }
    }
    let dash_v = session.dash.step(STEP);

    let max = if keys.pressed(KeyCode::ShiftLeft) {
        9.4
    } else {
        6.4
    };
    let target = if session.rip.is_some() {
        Vec3::ZERO
    } else {
        move_dir * max
    };
    let jump = session.actions.take_jump() && session.rip.is_none();
    let vertical = combat::vertical_speed(session.speed.y, grounded, jump, STEP);
    session.speed.y = 0.;
    session.speed = session
        .speed
        .move_towards(target, if grounded { 54. * STEP } else { 18. * STEP });
    if grounded {
        session.stride += session.speed.length() * 1.9 * STEP;
    }
    session.speed.y = vertical;

    let extra = Vec3::new(dash_v.x, 0., dash_v.y) + session.lunge_vel + session.player_knockback;
    session.lunge_vel *= 0.78;
    session.player_knockback *= 0.82;
    if session.lunge_vel.length_squared() < 0.04 {
        session.lunge_vel = Vec3::ZERO;
    }
    if session.player_knockback.length_squared() < 0.04 {
        session.player_knockback = Vec3::ZERO;
    }
    controller.translation = Some((session.speed + extra) * STEP);
}

type WorldCamera<'w, 's> = Single<
    'w,
    's,
    (&'static mut Transform, &'static mut Projection),
    (With<Sight>, Without<Player>),
>;

fn aim(
    (session, fov): (Res<Session>, Res<Fov>),
    time: Res<Time<Fixed>>,
    observer: (ReadRapierContext, Single<&Transform, With<Player>>),
    mut camera: WorldCamera<'_, '_>,
    mut framing: ResMut<scene::Framing>,
) {
    let session = session.into_inner();
    let (physics, body) = observer;
    let position = session.previous.lerp(
        body.into_inner().translation,
        time.into_inner().overstep_fraction(),
    );
    let eye = position + Vec3::Y * EYES;
    let look = session.facing() * Quat::from_rotation_x(session.pitch);
    let side = if session.left_shoulder { -1. } else { 1. };

    // Dramatic GoW camera zoom during the 3-phase chest-arm rip!
    let (rip_zoom, rip_tremor) = session.rip.map_or((0., Vec3::ZERO), |r| {
        let zoom = match rip_phase(r.progress) {
            (RipPhase::Clamp, u) => u,
            (RipPhase::Tug, _) => 1.0,
            (RipPhase::Snap, u) => 1.0 - u,
        };
        let t = r.progress * 65.;
        let shake = Vec3::new(t.sin() * 0.025, (t * 1.3).cos() * 0.022, 0.) * zoom;
        (zoom, shake)
    });

    let arm = look
        * Vec3::new(
            side * (1.48 - 0.30 * rip_zoom),
            1.12 - 0.20 * rip_zoom,
            3.05 - 1.08 * rip_zoom,
        );

    let mut fraction = 1.;
    let world_ctx = physics.single().ok();
    if !session.first_person
        && let Some(ref world) = world_ctx
        && let Some((_, impact)) = world.cast_shape(
            eye,
            Quat::IDENTITY,
            arm,
            &Collider::ball(0.18),
            ShapeCastOptions::with_max_time_of_impact(1.),
            QueryFilter::default().groups(CollisionGroups::new(Group::ALL, GROUP_WORLD)),
        )
    {
        fraction = (impact.time_of_impact - 0.02).max(0.);
    }
    framing.inside = session.first_person || fraction < 0.28;

    let (ref mut view, ref mut projection) = *camera;
    let base_fov = if framing.inside { fov.0 + 6. } else { fov.0 };
    let rip_fov = -4.5 * rip_zoom;
    if let Projection::Perspective(ref mut persp) = **projection {
        persp.fov = (base_fov + session.fov_boost + rip_fov).to_radians();
    }

    let fp_lean = look * Vec3::new(0., -0.05 * rip_zoom, -0.32 * rip_zoom);
    let cam_pos = if framing.inside {
        eye + fp_lean + session.shake_offset * 0.45 + rip_tremor
    } else {
        eye + arm * fraction + session.shake_offset + rip_tremor
    };
    let cam_rot = if framing.inside {
        look
    } else {
        let forward_target = eye + look * Vec3::new(0., -0.08, -14.);
        Transform::from_translation(cam_pos)
            .looking_at(forward_target, Vec3::Y)
            .rotation
    };
    **view = Transform::from_translation(cam_pos).with_rotation(cam_rot);

    let cam_forward = cam_rot * Vec3::NEG_Z;
    let aim_dist = world_ctx
        .and_then(|world| {
            world.cast_ray(
                cam_pos,
                cam_forward,
                22.,
                false,
                QueryFilter::default().groups(CollisionGroups::new(
                    Group::ALL,
                    GROUP_WORLD | GROUP_MONSTER,
                )),
            )
        })
        .map_or(14., |(_, toi)| toi.max(1.8));
    framing.eye = eye + fp_lean;
    framing.camera_rot = cam_rot;
    framing.aim_dir = cam_forward;
    framing.aim_point = cam_pos + cam_forward * aim_dist;
}

type ResetEntities = Or<(
    With<Monster>,
    With<ArmSegment>,
    With<ArmTarget>,
    With<Debris>,
    With<Burst>,
    With<TrailSegment>,
    With<ShockwaveRing>,
    With<ShockwaveShard>,
)>;

/// The HUD is drawn with the world, under the menus' interface.
fn hud_on_world(mut commands: Commands, sight: Single<Entity, With<Sight>>) {
    commands
        .entity(sight.into_inner())
        .insert(IsDefaultUiCamera);
}

/// Whether the fight is on: it is up, and nothing is open over it.
fn fighting(screen: Res<State<Screen>>, overlay: Res<Overlay>) -> bool {
    *screen.into_inner().get() == Screen::Playing && *overlay.into_inner() == Overlay::None
}

/// The fight runs while it is on: the world's time, the camera and the cursor are its then, and stand still and
/// the player's otherwise. The world is seen while the fight is up, settings or not.
fn follow(
    (screen, overlay): (Res<State<Screen>>, Res<Overlay>),
    mut followed: Local<Option<(Screen, Overlay)>>,
    mut session: ResMut<Session>,
    mut virtual_time: ResMut<Time<Virtual>>,
    mut cursor: Single<&mut CursorOptions>,
    mut sight: Single<&mut Camera, With<Sight>>,
) {
    let shown = (*screen.into_inner().get(), *overlay.into_inner());
    if *followed == Some(shown) {
        return;
    }
    *followed = Some(shown);
    let up = shown.0 == Screen::Playing;
    let on = up && shown.1 == Overlay::None;
    sight.is_active = up;
    session.active = on;
    session.actions = Actions::default();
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

/// A fresh field: as the fight starts, and on Enter.
fn restart(
    mut commands: Commands,
    kit: Res<scene::Kit>,
    mut virtual_time: ResMut<Time<Virtual>>,
    mut session: ResMut<Session>,
    mut player: Single<(&mut Transform, &mut KinematicCharacterController), With<Player>>,
    cleanup: Query<Entity, ResetEntities>,
) {
    for entity in &cleanup {
        commands.entity(entity).despawn();
    }
    virtual_time.set_relative_speed(1.0);
    *session = Session {
        active: session.active,
        first_person: session.first_person,
        left_shoulder: session.left_shoulder,
        ..Session::fresh()
    };
    player.0.translation = START;
    player.1.translation = None;
    monster::spawn_all(&mut commands, kit.into_inner());
}
