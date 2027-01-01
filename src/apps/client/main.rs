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
    input::mouse::AccumulatedMouseMotion,
    prelude::*,
    time::Real,
    window::{CursorGrabMode, CursorOptions},
};
use bevy_rapier3d::prelude::*;
use combat::{ComboState, DashState, HZ, MONSTER_COUNT, STEP, SwingPose};
use monster::{ArmTarget, Monster};
use scene::{Burst, Debris, GROUP_MONSTER, GROUP_PLAYER, GROUP_WORLD};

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
    pub combo: ComboState,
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
            combo: ComboState::default(),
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

    pub fn trigger_hitstop(&mut self, seconds: f32) {
        self.hitstop = self.hitstop.max(seconds);
    }

    pub fn kick_camera(&mut self, dir: Vec3, strength: f32, fov_deg: f32) {
        self.shake_vel += dir * (strength * 18.) + Vec3::Y * (strength * 4.);
        self.fov_boost = (self.fov_boost + fov_deg).min(9.0);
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
                title: "Swarm  /  Alien Chest-Arm Combat".into(),
                resolution: (1280, 720).into(),
                ..default()
            }),
            ..default()
        }))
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
        .add_systems(
            RunFixedMainLoop,
            (restart, controls, hitstop_tick)
                .chain()
                .in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop),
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
                hud::update,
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
    if !window.into_inner().focused || keys.just_pressed(KeyCode::Escape) {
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

    // Damped spring camera kick & FOV pulse.
    let accel = -180. * session.shake_offset - 22. * session.shake_vel;
    session.shake_vel += accel * dt;
    let shake_vel = session.shake_vel;
    session.shake_offset += shake_vel * dt;
    session.fov_boost = (session.fov_boost - dt * 28.).max(0.);

    if session.hitstop > 0. {
        session.hitstop = (session.hitstop - dt).max(0.);
        virtual_time.set_relative_speed(if session.hitstop > 0. { 0.05 } else { 1.0 });
    } else if (virtual_time.relative_speed() - 1.0).abs() > f32::EPSILON {
        virtual_time.set_relative_speed(1.0);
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
    if session.actions.take_dash() {
        let dash_dir = if move_dir.length_squared() > 0.01 {
            move_dir.xz()
        } else {
            (session.facing() * Vec3::NEG_Z).xz()
        };
        if session.dash.trigger(dash_dir) {
            audio::play_varied(&mut commands, &sounds.into_inner().dash, 1.0, 0.85);
            session.fov_boost = (session.fov_boost + 4.0).min(9.0);
        }
    }
    let dash_v = session.dash.step(STEP);

    let max = if keys.pressed(KeyCode::ShiftLeft) {
        9.4
    } else {
        6.4
    };
    let target = move_dir * max;
    let jump = session.actions.take_jump();
    let vertical = combat::vertical_speed(session.speed.y, grounded, jump, STEP);
    session.speed.y = 0.;
    session.speed = session
        .speed
        .move_towards(target, if grounded { 54. * STEP } else { 18. * STEP });
    if grounded {
        session.stride += session.speed.length() * 1.9 * STEP;
    }
    session.speed.y = vertical;

    // Combine base movement + combat dash + lunge step-in + monster swipe knockback.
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
    session: Res<Session>,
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
    let rip_pull = session.rip.map_or(0., |r| 0.35 * r.progress);
    let arm = look * Vec3::new(side * 1.32, 0.96, 2.35 + rip_pull);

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
    let base_fov = if framing.inside { 74. } else { 68. };
    if let Projection::Perspective(ref mut persp) = **projection {
        persp.fov = (base_fov + session.fov_boost).to_radians();
    }

    let cam_pos = if framing.inside {
        eye + session.shake_offset * 0.45
    } else {
        eye + arm * fraction + session.shake_offset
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

    // Unified reticle raycast so FP and TP share identical aiming against monsters and world.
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
    framing.eye = eye;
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
)>;

fn restart(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    kit: Res<scene::Kit>,
    mut virtual_time: ResMut<Time<Virtual>>,
    mut session: ResMut<Session>,
    mut player: Single<(&mut Transform, &mut KinematicCharacterController), With<Player>>,
    cleanup: Query<Entity, ResetEntities>,
) {
    if !keys.into_inner().just_pressed(KeyCode::Enter) {
        return;
    }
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
