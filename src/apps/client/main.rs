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
use drill::{Drill, Exchange, Impact};

const START: Vec3 = Vec3::new(0., 0.92, 7.);
const OPPONENT: Vec3 = Vec3::new(0., 0.92, 3.4);
const HZ: f32 = 120.;
const DT: f32 = 1. / HZ;
const EYES: f32 = 0.69;

#[derive(Component)]
struct Player;

#[derive(Component)]
struct Rival;

#[derive(Component)]
enum Sight {
    World,
    Hands,
}

#[derive(Default)]
struct Actions {
    jumping: bool,
    punch: bool,
    guard: bool,
}

#[derive(Resource, Default)]
struct Session {
    drill: Drill,
    active: bool,
    yaw: f32,
    pitch: f32,
    actions: Actions,
    speed: Vec3,
    previous: Vec3,
    opponent_previous: Vec3,
    stride: f32,
    rival_stride: f32,
    first_person: bool,
    left_shoulder: bool,
}

impl Session {
    fn fresh() -> Self {
        Self {
            previous: START,
            opponent_previous: OPPONENT,
            ..default()
        }
    }

    fn facing(&self) -> Quat {
        Quat::from_rotation_y(self.yaw)
    }

    fn fighting(&self) -> bool {
        self.active && !self.drill.finished() && self.drill.rival > 0
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Ring 04  /  Sparring".into(),
                resolution: (1280, 720).into(),
                canvas: Some("#range".into()),
                fit_canvas_to_parent: true,
                ..default()
            }),
            ..default()
        }))
        .add_audio_source::<audio::Effect>()
        .add_plugins(RapierPhysicsPlugin::<NoUserData>::default().in_fixed_schedule())
        .insert_resource(Time::<Fixed>::from_hz(f64::from(HZ)))
        .insert_resource(TimestepMode::Fixed {
            dt: 1. / HZ,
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
            (aim, scene::fighter::animate, scene::particles, hud::update).chain(),
        )
        .run();
}

fn player(mut commands: Commands) {
    let body = |position| {
        (
            Transform::from_translation(position),
            RigidBody::KinematicPositionBased,
            Collider::capsule_y(0.55, 0.35),
            KinematicCharacterController {
                offset: CharacterLength::Absolute(0.01),
                snap_to_ground: Some(CharacterLength::Absolute(0.24)),
                ..default()
            },
        )
    };
    commands.spawn((Player, body(START)));
    commands.spawn((Rival, body(OPPONENT)));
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
    if !window.into_inner().focused
        || keys.just_pressed(KeyCode::Escape)
        || session.drill.finished()
    {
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
    if session.fighting() {
        session.yaw -= motion.delta.x * 0.0023;
        session.pitch = (session.pitch - motion.delta.y * 0.0023).clamp(-1.2, 1.2);
        session.actions.jumping |= keys.just_pressed(KeyCode::Space);
        session.actions.punch |= click;
        session.actions.guard = mouse.pressed(MouseButton::Right);
    } else if click && !session.active {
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
    if !session.fighting() {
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
    let max = if session.drill.guarded {
        2.4
    } else if keys.pressed(KeyCode::ShiftLeft) {
        8.
    } else {
        5.2
    };
    let target = session.facing() * input.normalize_or_zero() * max;
    let jump = std::mem::take(&mut session.actions.jumping);
    let vertical = drill::vertical_speed(session.speed.y, grounded, jump, 1. / HZ);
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

fn fight(
    mut commands: Commands,
    mut session: ResMut<Session>,
    player: Single<&Transform, With<Player>>,
    rival: Single<(&Transform, &mut KinematicCharacterController), With<Rival>>,
    sounds: Res<audio::Sounds>,
) {
    let (other, mut controller) = rival.into_inner();
    session.opponent_previous = other.translation;
    if !session.active && !session.drill.finished() {
        return;
    }
    let position = player.into_inner().translation;
    let offset = other.translation - position;
    let horizontal = offset.with_y(0.);
    let direction = horizontal.normalize_or_zero();
    let input = Exchange {
        distance: horizontal.length(),
        height: offset.y,
        facing: direction.dot(session.facing() * Vec3::NEG_Z),
        punch: std::mem::take(&mut session.actions.punch),
        guard: session.actions.guard,
    };
    let sounds = sounds.into_inner();
    if session.drill.advance(DT, input) {
        commands.spawn((AudioPlayer(sounds.swing.clone()), PlaybackSettings::DESPAWN));
    }
    let drill = &session.drill;
    if drill.just_hit() {
        let point = if drill.last == Impact::Landed {
            other.translation - direction * 0.25
        } else {
            position + direction * 0.43
        };
        commands.spawn(scene::Spark(point + Vec3::Y * 0.49));
        commands.spawn((AudioPlayer(sounds.hit.clone()), PlaybackSettings::DESPAWN));
    }
    let speed = if drill.chasing() && input.distance > 1.08 {
        1.55 + f32::from(drill.round) * 0.42
    } else {
        0.
    };
    session.rival_stride += speed * 3.6 * DT;
    controller.translation = Some((-direction * speed - Vec3::Y) * DT);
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
    let arm = look * Vec3::new(side * 1.31, 0.57, 1.09);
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
            // Converge on the opponent at arm's length, regardless of shoulder.
            view.translation += arm * fraction;
            view.look_at(eye + look * Vec3::new(0., -0.24, -1.71), Vec3::Y);
        }
    }
}

fn restart(
    keys: Res<ButtonInput<KeyCode>>,
    mut session: ResMut<Session>,
    mut body: Single<&mut Transform, With<Player>>,
    mut rival: Single<&mut Transform, (With<Rival>, Without<Player>)>,
) {
    let reset = keys.into_inner().just_pressed(KeyCode::Enter);
    if !(reset
        || session.active
            && session.drill.rival == 0
            && !session.drill.finished()
            && session.drill.rest <= 0.)
    {
        return;
    }
    let mut drill = std::mem::take(&mut session.drill);
    if reset {
        drill.restart();
    } else {
        drill.next_round();
    }
    *session = Session {
        drill,
        active: session.active,
        first_person: session.first_person,
        left_shoulder: session.left_shoulder,
        ..Session::fresh()
    };
    body.translation = START;
    rival.translation = OPPONENT;
}
