//! Exercise the actual Bevy schedules and Rapier collision filters without a display.
use bevy::{
    input::mouse::AccumulatedMouseMotion, prelude::*, state::app::StatesPlugin,
    time::TimeUpdateStrategy, window::CursorOptions,
};
use bevy_rapier3d::prelude::{CollisionGroups, Velocity};
use combat::{FinisherDeck, FinisherKind, FlightPhase, MONSTER_COUNT, RipPhase};
use gameplay::{
    GROUP_WORLD, GameplayPlugin, MatchState, Monster, MonsterState, Player, PlayerInput,
    PlayerMotion, RipState,
};
use menu::{
    Screen,
    fov::Fov,
    save::{Saved, Start},
    ui::Overlay,
};
use std::time::Duration;

fn arena() -> App {
    arena_from(None)
}

/// The game headless, its fight started from `start`: a saved game, or a new one.
fn arena_from(start: Option<Saved>) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, StatesPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            20,
        )))
        .insert_state(Screen::Playing)
        .insert_resource(Start(start))
        .init_resource::<Overlay>()
        .init_resource::<Fov>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<AccumulatedMouseMotion>()
        .add_plugins(GameplayPlugin);
    app.world_mut().spawn((
        Window {
            focused: true,
            ..default()
        },
        CursorOptions::default(),
    ));
    app.finish();
    app.cleanup();
    app.update();
    app.world_mut().resource_mut::<RipState>().deck = FinisherDeck::seeded(412);
    app
}

fn frames(app: &mut App, n: u16) {
    for _ in 0..n {
        app.update();
    }
}

fn press(app: &mut App) {
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Left);
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .clear();
}

fn release(app: &mut App) {
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .release(MouseButton::Left);
}

fn living(world: &mut World) -> usize {
    world
        .query::<&Monster>()
        .iter(world)
        .filter(|m| m.state != MonsterState::Dying)
        .count()
}

fn start_rip(app: &mut App) -> (Entity, Entity) {
    let world = app.world_mut();
    let hero = world
        .query_filtered::<&Transform, With<Player>>()
        .single(world)
        .expect("one player")
        .translation;
    let (victim, arm) = {
        let (id, monster, mut pose) = world
            .query::<(Entity, &Monster, &mut Transform)>()
            .iter_mut(world)
            .find(|(_, m, _)| m.state == MonsterState::Stalking)
            .expect("living alien");
        pose.translation = hero.with_y(1.28) + Vec3::NEG_Z * 3.;
        pose.rotation = Quat::from_rotation_y(std::f32::consts::PI);
        (id, monster.chest_arm_root)
    };
    world.resource_mut::<PlayerInput>().yaw = 0.;
    press(app);
    let action = app.world().resource::<RipState>().active.expect("grabbed");
    assert_eq!(action.victim, victim);
    (victim, arm)
}

#[test]
fn misses_and_holding_do_not_queue_grabs() {
    let mut app = arena();
    press(&mut app);
    frames(&mut app, 230);
    let state = app.world().resource::<RipState>();
    assert!(state.active.is_none());
    assert!(state.target.is_some());
    assert_eq!(app.world().resource::<MatchState>().ripped, 0);
}

#[test]
fn snap_isolates_the_victim_then_discards_the_same_arm() {
    let mut app = arena();
    let (victim, arm) = start_rip(&mut app);
    frames(&mut app, 12);
    assert!(app.world().get::<ChildOf>(arm).is_some());
    assert_eq!(app.world().resource::<MatchState>().ripped, 0);
    app.update();
    let world = app.world_mut();
    assert_eq!(living(world), usize::from(MONSTER_COUNT));
    assert_eq!(world.resource::<MatchState>().ripped, 1);
    assert!(world.get::<ChildOf>(arm).is_none());
    assert!(world.get::<Velocity>(arm).is_none());
    assert_eq!(
        world
            .get::<CollisionGroups>(victim)
            .expect("victim")
            .filters,
        GROUP_WORLD
    );
    assert_eq!(
        world.get::<Velocity>(victim).expect("locked").linear,
        Vec3::ZERO
    );
    frames(&mut app, 14);
    assert_eq!(
        app.world()
            .get::<Velocity>(victim)
            .expect("still locked")
            .linear,
        Vec3::ZERO
    );
    app.update();
    let world = app.world_mut();
    for (id, v) in world
        .query_filtered::<(Entity, &Velocity), With<Monster>>()
        .iter(world)
    {
        assert_eq!(id == victim, v.linear.length() > 10.);
    }
    release(&mut app);
    press(&mut app);
    frames(&mut app, 22);
    assert_eq!(
        app.world()
            .get::<CollisionGroups>(arm)
            .expect("discarded")
            .filters,
        GROUP_WORLD
    );
    frames(&mut app, 180);
    assert_eq!(app.world().resource::<MatchState>().ripped, 1);
    assert!(app.world().get_entity(arm).is_err());
    assert!(app.world().get_entity(victim).is_err());
    assert_eq!(living(app.world_mut()), usize::from(MONSTER_COUNT));
}

#[test]
fn pause_and_reset_during_freeze_do_not_leave_time_stopped() {
    let mut app = arena();
    let (_, arm) = start_rip(&mut app);
    frames(&mut app, 13);
    *app.world_mut().resource_mut::<Overlay>() = Overlay::Settings;
    frames(&mut app, 80);
    assert_eq!(
        app.world()
            .resource::<RipState>()
            .active
            .expect("suspended")
            .clock
            .phase(),
        RipPhase::Snap
    );
    *app.world_mut().resource_mut::<Overlay>() = Overlay::None;
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Enter);
    app.update();
    let world = app.world_mut();
    assert!(world.resource::<RipState>().active.is_none());
    assert!(world.get_entity(arm).is_err());
    assert_eq!(world.resource::<MatchState>().ripped, 0);
    let time = world.resource::<Time<Virtual>>();
    assert!(!time.is_paused());
    assert!((time.relative_speed() - 1.).abs() < f32::EPSILON);
    assert_eq!(living(world), usize::from(MONSTER_COUNT));
}

#[test]
fn consecutive_rips_replenish_the_crowd_and_retire_all_props() {
    let mut app = arena();
    frames(&mut app, 220);
    let mut launched = Vec::new();
    let mut bag = Vec::new();
    for count in 1..=100 {
        if bag.len() == FinisherKind::ALL.len() {
            bag.clear();
        }
        let mut input = app.world_mut().resource_mut::<PlayerInput>();
        input.first_person = (count - 1) / 20 % 2 == 1;
        input.left_shoulder = (count - 1) / 10 % 2 == 1;
        // Pan across the crowd while reinforcements approach.
        for _ in 0..1100 {
            if app.world().resource::<RipState>().target.is_some() {
                break;
            }
            app.world_mut().resource_mut::<PlayerInput>().yaw += 0.08;
            app.update();
        }
        press(&mut app);
        release(&mut app);
        let action = app
            .world()
            .resource::<RipState>()
            .active
            .expect("available chest");
        let victim = action.victim;
        assert!(!bag.contains(&action.kind));
        bag.push(action.kind);
        let arm = app
            .world()
            .get::<Monster>(victim)
            .expect("victim")
            .chest_arm_root;
        launched.extend([victim, arm]);
        frames(&mut app, 28);
        let velocity = app
            .world()
            .get::<Velocity>(victim)
            .expect("launched")
            .linear;
        assert!((velocity - action.vector(action.kind.spec().launch)).length() < 0.001);
        frames(&mut app, 20);
        let world = app.world_mut();
        assert!(world.resource::<RipState>().active.is_none());
        assert_eq!(world.resource::<MatchState>().ripped, count);
        assert_eq!(living(world), usize::from(MONSTER_COUNT));
        assert!(
            launched
                .iter()
                .filter(|&&id| world.get_entity(id).is_ok())
                .count()
                <= 20
        );
    }
    frames(&mut app, 160);
    assert!(
        launched
            .into_iter()
            .all(|id| app.world().get_entity(id).is_err())
    );
}

fn set_focus(world: &mut World, focused: bool) {
    world
        .query::<&mut Window>()
        .single_mut(world)
        .expect("window")
        .focused = focused;
}

#[test]
fn focus_loss_suspends_and_return_to_title_clears_the_grab() {
    let mut app = arena();
    let (victim, arm) = start_rip(&mut app);
    frames(&mut app, 7);
    set_focus(app.world_mut(), false);
    frames(&mut app, 80);
    assert_eq!(app.world().resource::<MatchState>().ripped, 0);
    set_focus(app.world_mut(), true);
    release(&mut app);
    press(&mut app);
    frames(&mut app, 7);
    assert_eq!(app.world().resource::<MatchState>().ripped, 1);
    app.world_mut()
        .resource_mut::<NextState<Screen>>()
        .set(Screen::Title);
    app.update();
    let world = app.world_mut();
    assert!(world.get_entity(victim).is_err());
    assert!(world.get_entity(arm).is_err());
    assert!(world.resource::<RipState>().active.is_none());
    assert_eq!(living(world), 0);
    assert!((world.resource::<Time<Virtual>>().relative_speed() - 1.).abs() < f32::EPSILON);
    world
        .resource_mut::<NextState<Screen>>()
        .set(Screen::Playing);
    app.update();
    assert_eq!(living(app.world_mut()), usize::from(MONSTER_COUNT));
}

#[test]
fn neo_hold_space_launches_blasts_nearby_monster_and_blocks_air_rips() {
    let mut app = arena();
    frames(&mut app, 10);
    // Place one monster right inside the takeoff sonic-boom radius.
    let victim = {
        let world = app.world_mut();
        let hero = world
            .query_filtered::<&Transform, With<Player>>()
            .single(world)
            .expect("one player")
            .translation;
        let (id, mut pose) = world
            .query_filtered::<(Entity, &mut Transform), With<Monster>>()
            .iter_mut(world)
            .next()
            .expect("living alien");
        pose.translation = hero.with_y(1.28) + Vec3::NEG_Z * 3.2;
        id
    };

    // Hold Space through the 1.25 s Neo crouch charge into takeoff and flight.
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Space);
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .clear_just_pressed(KeyCode::Space);
    frames(&mut app, 85);

    let world = app.world_mut();
    let hero_y = world
        .query_filtered::<&Transform, With<Player>>()
        .single(world)
        .expect("player")
        .translation
        .y;
    assert!(hero_y > 5.0, "expected player airborne, got y={hero_y}");
    assert!(world.resource::<PlayerMotion>().flight.is_flying());
    assert!(world.resource::<RipState>().target.is_none());
    let monster = world.get::<Monster>(victim).expect("blasted alien");
    assert!(matches!(monster.state, MonsterState::Knocked { .. }));

    // Release Space: the climb carries on up, then the player falls gracefully back to the ground.
    world
        .resource_mut::<ButtonInput<KeyCode>>()
        .release(KeyCode::Space);
    frames(&mut app, 280);
    let world = app.world_mut();
    let landed_y = world
        .query_filtered::<&Transform, With<Player>>()
        .single(world)
        .expect("player")
        .translation
        .y;
    assert!(
        landed_y < 1.5,
        "expected player back on ground, got y={landed_y}"
    );
    assert_eq!(
        world.resource::<PlayerMotion>().flight.phase,
        FlightPhase::Grounded
    );
}

#[test]
fn one_long_frame_detaches_launches_and_recovers_once() {
    let mut app = arena();
    let (victim, arm) = start_rip(&mut app);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs(1)));
    app.update();
    let world = app.world_mut();
    assert_eq!(world.resource::<MatchState>().ripped, 1);
    assert!(world.resource::<RipState>().active.is_none());
    assert!(world.get::<ChildOf>(arm).is_none());
    for id in [victim, arm] {
        assert_eq!(
            world.get::<CollisionGroups>(id).expect("debris").filters,
            GROUP_WORLD
        );
        assert!(world.get::<Velocity>(id).expect("launch").linear.length() > 0.);
    }
    assert!((world.resource::<Time<Virtual>>().relative_speed() - 1.).abs() < f32::EPSILON);
    app.update();
    assert_eq!(app.world().resource::<MatchState>().ripped, 1);
}

#[test]
fn environment_probe_tracks_gameplay_camera_activation() {
    use bevy::light::AtmosphereEnvironmentMapLight;
    use bevy::pbr::AtmosphereSettings;

    let mut app = arena();
    for screen in [Screen::Playing, Screen::Title, Screen::Playing] {
        app.world_mut()
            .resource_mut::<NextState<Screen>>()
            .set(screen);
        app.update();
        let world = app.world_mut();
        let (camera, probe, atmosphere) = world
            .query_filtered::<(
                &Camera,
                Has<AtmosphereEnvironmentMapLight>,
                Has<AtmosphereSettings>,
            ), With<Camera3d>>()
            .single(world)
            .expect("one world camera");
        assert_eq!(camera.is_active, screen == Screen::Playing);
        assert_eq!(probe, camera.is_active);
        assert_eq!(atmosphere, camera.is_active);
    }
}

#[test]
fn continue_resumes_the_saved_place_and_count_and_enter_starts_over() {
    let saved = Saved {
        position: Vec3::new(64., 0.96, -48.),
        yaw: 1.2,
        pitch: -0.3,
        ripped: 7,
    };
    let mut app = arena_from(Some(saved));
    let world = app.world_mut();
    let hero = world
        .query_filtered::<&Transform, With<Player>>()
        .single(world)
        .expect("player")
        .translation;
    assert!(
        hero.xz().distance(saved.position.xz()) < 0.5,
        "hero at {hero}"
    );
    let input = world.resource::<PlayerInput>();
    assert!((input.yaw - saved.yaw).abs() < f32::EPSILON);
    assert!((input.pitch - saved.pitch).abs() < f32::EPSILON);
    assert_eq!(world.resource::<MatchState>().ripped, saved.ripped);
    assert!(
        world.resource::<Start>().0.is_none(),
        "a save starts one fight"
    );
    let crowd: Vec<Vec2> = world
        .query_filtered::<&Transform, With<Monster>>()
        .iter(world)
        .map(|t| t.translation.xz())
        .collect();
    assert_eq!(crowd.len(), usize::from(MONSTER_COUNT));
    assert!(crowd.iter().all(|p| p.distance(saved.position.xz()) < 40.));

    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Enter);
    app.update();
    let world = app.world_mut();
    let hero = world
        .query_filtered::<&Transform, With<Player>>()
        .single(world)
        .expect("player")
        .translation;
    assert!(
        hero.xz().length() < 0.5,
        "Enter starts over at the start, hero at {hero}"
    );
    assert_eq!(world.resource::<MatchState>().ripped, 0);
}
