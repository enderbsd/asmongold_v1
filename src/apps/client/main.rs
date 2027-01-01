#![forbid(unsafe_code)]
#![cfg_attr(windows, windows_subsystem = "windows")]

mod audio;
mod hud;
mod scene;

use bevy::{
    audio::AddAudioSource,
    input::mouse::AccumulatedMouseMotion,
    prelude::*,
    window::{CursorGrabMode, CursorOptions},
};
use bevy_rapier3d::prelude::*;
use horde::{Horde, STEP};

const START: Vec3 = Vec3::new(0., 0.92, 0.);
const HZ: f32 = 120.;
const EYES: f32 = 0.69;

#[derive(Component)]
struct Player;

#[derive(Component)]
enum Sight {
    World,
    Hands,
}

#[derive(Default)]
struct Actions {
    jumping: bool,
    punch: bool,
    held: bool,
}

#[derive(Resource, Default)]
struct Session {
    horde: Horde,
    active: bool,
    yaw: f32,
    pitch: f32,
    actions: Actions,
    speed: Vec3,
    previous: Vec3,
    stride: f32,
    first_person: bool,
    left_shoulder: bool,
}

impl Session {
    fn fresh() -> Self {
        Self {
            previous: START,
            ..default()
        }
    }

    fn facing(&self) -> Quat {
        Quat::from_rotation_y(self.yaw)
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Swarm  /  1,000 monsters".into(),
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
            substeps: 1,
        })
        .insert_resource(ClearColor(Color::srgb_u8(110, 192, 221)))
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb_u8(208, 230, 255),
            brightness: 420.,
            ..default()
        })
        .insert_resource(Session::fresh())
        .add_systems(Startup, (player, scene::build, hud::setup, audio::setup))
        .add_systems(
            RunFixedMainLoop,
            (restart, controls)
                .chain()
                .in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop),
        )
        .add_systems(
            FixedUpdate,
            (fight, walk).chain().before(PhysicsSet::SyncBackend),
        )
        .add_systems(
            Update,
            (
                aim,
                scene::fighter::animate,
                scene::monsters,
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
        Collider::capsule_y(0.55, 0.35),
        KinematicCharacterController {
            offset: CharacterLength::Absolute(0.01),
            snap_to_ground: Some(CharacterLength::Absolute(0.24)),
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
    let click = mouse.just_pressed(MouseButton::Left);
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
        session.pitch = (session.pitch - motion.delta.y * 0.0023).clamp(-1.2, 1.2);
        session.actions.jumping |= keys.just_pressed(KeyCode::Space);
        session.actions.punch |= click;
        session.actions.held = mouse.pressed(MouseButton::Left);
    } else if click {
        session.active = true;
        cursor.visible = false;
        cursor.grab_mode = CursorGrabMode::Locked;
    }
}

fn walk(
    mut session: ResMut<Session>,
    keys: Res<ButtonInput<KeyCode>>,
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
    let max = if keys.pressed(KeyCode::ShiftLeft) {
        8.
    } else {
        5.2
    };
    let target = session.facing() * input.normalize_or_zero() * max;
    let jump = std::mem::take(&mut session.actions.jumping);
    let vertical = horde::vertical_speed(session.speed.y, grounded, jump, STEP);
    session.speed.y = 0.;
    session.speed = session
        .speed
        .move_towards(target, if grounded { 46. / HZ } else { 15. / HZ });
    if grounded {
        session.stride += session.speed.length() * 1.9 / HZ;
    }
    session.speed.y = vertical;
    controller.translation = Some(session.speed / HZ);
}

fn aim(
    session: Res<Session>,
    time: Res<Time<Fixed>>,
    observer: (ReadRapierContext, Single<&Transform, With<Player>>),
    mut cameras: Query<(&mut Transform, &Sight), Without<Player>>,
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
    let arm = look * Vec3::new(side * 1.25, 1.05, 1.65);
    let mut fraction = 1.;
    if !session.first_person
        && let Ok(world) = physics.single()
        && let Some((_, impact)) = world.cast_shape(
            eye,
            Quat::IDENTITY,
            arm,
            &Collider::ball(0.16),
            ShapeCastOptions::with_max_time_of_impact(1.),
            QueryFilter::exclude_kinematic(),
        )
    {
        fraction = (impact.time_of_impact - 0.01).max(0.);
    }
    framing.inside = session.first_person || fraction < 0.27;
    for (mut view, world) in &mut cameras {
        *view = Transform::from_translation(eye).with_rotation(look);
        if matches!(world, Sight::World) && !framing.inside {
            // Converge on the punch at arm's length, regardless of shoulder.
            view.translation += arm * fraction;
            view.look_at(eye + look * Vec3::new(0., -0.32, -2.1), Vec3::Y);
        }
    }
}

fn fight(
    mut commands: Commands,
    mut session: ResMut<Session>,
    player: Single<&Transform, With<Player>>,
    sounds: Res<audio::Sounds>,
) {
    if !session.active {
        return;
    }
    let position = player.into_inner().translation;
    let forward = session.facing() * Vec3::NEG_Z;
    let punch = std::mem::take(&mut session.actions.punch) || session.actions.held;
    let strike = session
        .horde
        .step(position.xz(), forward.xz(), position.y - START.y, punch);
    let sounds = sounds.into_inner();
    if strike.started {
        commands.spawn((AudioPlayer(sounds.swing.clone()), PlaybackSettings::DESPAWN));
    }
    if strike.hits > 0 {
        commands.spawn(scene::Spark(Vec3::new(
            strike.impact.x,
            1.,
            strike.impact.y,
        )));
        commands.spawn((AudioPlayer(sounds.hit.clone()), PlaybackSettings::DESPAWN));
    }
}

fn restart(
    keys: Res<ButtonInput<KeyCode>>,
    mut session: ResMut<Session>,
    mut body: Single<&mut Transform, With<Player>>,
) {
    if !keys.into_inner().just_pressed(KeyCode::Enter) {
        return;
    }
    *session = Session {
        active: session.active,
        first_person: session.first_person,
        left_shoulder: session.left_shoulder,
        ..Session::fresh()
    };
    body.translation = START;
}
