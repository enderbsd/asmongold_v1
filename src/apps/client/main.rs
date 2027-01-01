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
use drill::Drill;

const START: Vec3 = Vec3::new(0., 0.92, 9.);
const HZ: f32 = 120.;
const EYES: f32 = 0.69;

#[derive(Component)]
struct Player;

#[derive(Component)]
struct Sight;

#[derive(Component)]
struct Plate(usize);

#[derive(Default, PartialEq)]
enum Trigger {
    #[default]
    Idle,
    Capturing,
    Held,
}

#[derive(Resource, Default)]
struct Session {
    drill: Drill,
    active: bool,
    yaw: f32,
    pitch: f32,
    jumping: bool,
    speed: Vec3,
    previous: Vec3,
    stride: f32,
    trigger: Trigger,
}

impl Session {
    fn look(&self) -> Quat {
        Quat::from_euler(EulerRot::YXZ, self.yaw, self.pitch, 0.)
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Range 04  /  FPS Lab".into(),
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
        .insert_resource(Session {
            previous: START,
            ..default()
        })
        .add_systems(Startup, (player, scene::build, hud::setup, audio::setup))
        .add_systems(
            RunFixedMainLoop,
            (restart, controls)
                .chain()
                .in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop),
        )
        .add_systems(FixedUpdate, walk.before(PhysicsSet::SyncBackend))
        .add_systems(
            Update,
            (aim, shoot, scene::animate, scene::particles, hud::update).chain(),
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
            autostep: Some(CharacterAutostep {
                max_height: CharacterLength::Absolute(0.32),
                min_width: CharacterLength::Absolute(0.15),
                include_dynamic_bodies: false,
            }),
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
    let window = window.into_inner();
    let click = mouse.just_pressed(MouseButton::Left);
    if !window.focused || keys.just_pressed(KeyCode::Escape) || session.drill.finished() {
        session.active = false;
        session.trigger = Trigger::Idle;
        session.jumping = false;
        cursor.visible = true;
        cursor.grab_mode = CursorGrabMode::None;
    } else if session.active {
        session.yaw -= motion.delta.x * 0.0023;
        session.pitch = (session.pitch - motion.delta.y * 0.0023).clamp(-1.52, 1.52);
        session.jumping |= keys.just_pressed(KeyCode::Space);
        session.trigger = match (
            session.trigger == Trigger::Capturing,
            click,
            mouse.pressed(MouseButton::Left),
        ) {
            (true, false, true) => Trigger::Capturing,
            (_, true, _) | (_, _, true) => Trigger::Held,
            _ => Trigger::Idle,
        };
        if keys.just_pressed(KeyCode::KeyR) {
            session.drill.reload();
        }
    } else if click {
        session.active = true;
        session.trigger = Trigger::Capturing;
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
    let target = Quat::from_rotation_y(session.yaw) * input.normalize_or_zero() * max;
    let jump = std::mem::take(&mut session.jumping);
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

fn aim(
    session: Res<Session>,
    time: Res<Time<Fixed>>,
    body: Single<&Transform, With<Player>>,
    mut cameras: Query<&mut Transform, (With<Sight>, Without<Player>)>,
) {
    let session = session.into_inner();
    let position = session.previous.lerp(
        body.into_inner().translation,
        time.into_inner().overstep_fraction(),
    );
    for mut view in &mut cameras {
        view.translation = position + Vec3::Y * EYES;
        view.rotation = session.look();
    }
}

fn shoot(
    mut commands: Commands,
    mut session: ResMut<Session>,
    time: Res<Time>,
    cast: (ReadRapierContext, Single<Entity, With<Player>>),
    sounds: Res<audio::Sounds>,
    view: Single<&Transform, With<scene::WorldCamera>>,
    mut plates: Query<(&Plate, &mut Visibility)>,
) {
    let active = session.active;
    session
        .drill
        .advance(time.into_inner().delta_secs(), active);
    if !session.active {
        return;
    }
    if session.trigger != Trigger::Held || !session.drill.fire() {
        return;
    }
    let (physics, player) = cast;
    let sounds = sounds.into_inner();
    let view = view.into_inner();
    commands.spawn((AudioPlayer(sounds.shot.clone()), PlaybackSettings::DESPAWN));
    let Ok(world) = physics.single() else {
        return;
    };
    let direction = *view.forward();
    let Some((entity, distance)) = world.cast_ray(
        view.translation,
        direction,
        100.,
        true,
        QueryFilter::default().exclude_collider(player.into_inner()),
    ) else {
        return;
    };
    if let Ok((plate, mut visible)) = plates.get_mut(entity)
        && session.drill.strike(plate.0)
    {
        *visible = Visibility::Hidden;
        commands.entity(entity).insert(ColliderDisabled);
        commands.spawn((AudioPlayer(sounds.hit.clone()), PlaybackSettings::DESPAWN));
    }
    commands.spawn(scene::Spark(
        view.translation + direction * (distance - 0.035),
    ));
}

fn restart(
    keys: Res<ButtonInput<KeyCode>>,
    mut session: ResMut<Session>,
    mut commands: Commands,
    mut plates: Query<(Entity, &mut Visibility), With<Plate>>,
    mut body: Single<&mut Transform, With<Player>>,
) {
    if !keys.into_inner().just_pressed(KeyCode::Enter) {
        return;
    }
    for (entity, mut visible) in &mut plates {
        *visible = Visibility::Inherited;
        commands.entity(entity).remove::<ColliderDisabled>();
    }
    let mut drill = std::mem::take(&mut session.drill);
    drill.restart();
    *session = Session {
        previous: START,
        drill,
        active: session.active,
        ..default()
    };
    body.translation = START;
}
