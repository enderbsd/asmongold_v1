//! Exercise the actual Bevy schedules and Rapier collision filters without a display.
use bevy::{
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll},
    prelude::*,
    state::app::StatesPlugin,
    time::TimeUpdateStrategy,
    window::CursorOptions,
};
use bevy_rapier3d::prelude::{CollisionGroups, Velocity};
use combat::{FinisherDeck, FinisherKind, FlightPhase, MONSTER_COUNT, RipPhase};
use gameplay::{
    CameraRig, CrystalKagune, GROUP_WORLD, GameplayPlugin, MatchState, Monster, MonsterState,
    Player, PlayerInput, PlayerMotion, RipState,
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
        .init_resource::<AccumulatedMouseScroll>()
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
    start_rip_on(app, None)
}

fn start_rip_on(app: &mut App, target: Option<Entity>) -> (Entity, Entity) {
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
            .find(|(id, m, _)| m.state == MonsterState::Stalking && target.is_none_or(|t| t == *id))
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
fn crystal_fans_move_with_the_torso_and_leave_with_the_victim() {
    let mut app = arena();
    let world = app.world_mut();
    let fans: Vec<_> = world
        .query::<(Entity, &CrystalKagune)>()
        .iter(world)
        .map(|(id, fan)| (id, fan.blades))
        .collect();
    assert_eq!(fans.len(), usize::from(MONSTER_COUNT).div_ceil(5));
    let (id, blades) = fans[0];
    assert_eq!(blades.len(), 22);
    let first = blades[0];
    let torso = world.get::<ChildOf>(first).unwrap().parent();
    for (i, blade) in blades.iter().enumerate() {
        let mesh = world.get::<Mesh3d>(*blade).unwrap();
        assert_eq!(mesh, world.get::<Mesh3d>(fans[1].1[i]).unwrap());
        let normals = world
            .resource::<Assets<Mesh>>()
            .get(&mesh.0)
            .unwrap()
            .attribute(Mesh::ATTRIBUTE_NORMAL)
            .unwrap()
            .as_float3()
            .unwrap();
        assert!(
            normals.len() > 100 && normals.iter().all(|n| Vec3::from_array(*n).is_normalized())
        );
    }
    let pose = *world.get::<Transform>(first).unwrap();
    frames(&mut app, 8);
    assert_ne!(
        pose.rotation,
        app.world().get::<Transform>(first).unwrap().rotation
    );
    let (_, arm) = start_rip_on(&mut app, Some(id));
    frames(&mut app, 13);
    assert!(app.world().get::<ChildOf>(arm).is_none());
    for blade in blades {
        assert_eq!(app.world().get::<ChildOf>(blade).unwrap().parent(), torso);
    }
    frames(&mut app, 240);
    assert!(
        blades
            .iter()
            .all(|&blade| app.world().get_entity(blade).is_err())
    );
    assert_eq!(living(app.world_mut()), usize::from(MONSTER_COUNT));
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

#[test]
fn scrolling_in_looks_through_the_eyes_and_out_returns_over_the_shoulder() {
    let mut app = arena();
    let scroll = |app: &mut App, lines: f32| {
        app.world_mut()
            .resource_mut::<AccumulatedMouseScroll>()
            .delta = Vec2::new(0., lines);
        app.update();
        app.world().resource::<PlayerInput>().first_person
    };
    assert!(!scroll(&mut app, 0.), "the fight starts over the shoulder");
    assert!(scroll(&mut app, 1.), "scrolling in enters first person");
    assert!(scroll(&mut app, 0.), "a still wheel keeps the view");
    assert!(
        scroll(&mut app, 2.),
        "scrolling further in stays in first person"
    );
    assert!(
        !scroll(&mut app, -1.),
        "scrolling out returns over the shoulder"
    );
    assert!(
        !scroll(&mut app, -1.),
        "scrolling further out stays over the shoulder"
    );
}

#[test]
fn the_view_glides_between_the_shoulder_and_the_eyes() {
    let mut app = arena();
    frames(&mut app, 50);
    // How far behind the hero the camera hangs, across the ground.
    let behind = |app: &mut App| {
        let world = app.world_mut();
        let hero = world
            .query_filtered::<&Transform, With<Player>>()
            .single(world)
            .expect("player")
            .translation;
        let rig = world.resource::<CameraRig>();
        ((rig.eye - hero).xz().length(), rig.inside)
    };
    let (shoulder, inside) = behind(&mut app);
    assert!(
        shoulder > 3. && !inside,
        "starts over the shoulder, {shoulder} m back"
    );
    for (lines, toward) in [(1., 0.), (-1., shoulder)] {
        app.world_mut()
            .resource_mut::<AccumulatedMouseScroll>()
            .delta = Vec2::new(0., lines);
        app.update();
        app.world_mut()
            .resource_mut::<AccumulatedMouseScroll>()
            .delta = Vec2::ZERO;
        let mut last = behind(&mut app).0;
        assert!(
            (last - toward).abs() > 0.8 * shoulder,
            "the first frame only starts the glide, {last} m back"
        );
        // 20 ms frames: 0.35 s of glide is 18 of them.
        for _ in 0..17 {
            app.update();
            let now = behind(&mut app).0;
            assert!(
                (now - toward).abs() < (last - toward).abs() + 1e-4,
                "{now} after {last}"
            );
            last = now;
        }
        frames(&mut app, 2);
        let (end, inside) = behind(&mut app);
        assert!((end - toward).abs() < 0.05, "arrives, {end} m back");
        assert_eq!(
            inside,
            lines > 0.,
            "the body swaps for the hands only in the head"
        );
    }
}

mod condensation {
    use super::{arena, frames};
    use bevy::{mesh::VertexAttributeValues, prelude::*, time::TimeUpdateStrategy};
    use bevy_rapier3d::prelude::{Collider, CollisionGroups, Group};
    use combat::FlightPhase;
    use gameplay::{FlightRibbon, GROUP_WORLD, Player, PlayerInput, PlayerMotion};
    use menu::ui::Overlay;
    use std::time::Duration;

    fn airborne(fps: u16, velocity: Vec3) -> App {
        let mut app = arena();
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
            1. / f64::from(fps),
        )));
        let world = app.world_mut();
        let start = Vec3::Y * 400.;
        world
            .query_filtered::<&mut Transform, With<Player>>()
            .single_mut(world)
            .unwrap()
            .translation = start;
        world
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Space);
        let mut motion = world.resource_mut::<PlayerMotion>();
        motion.previous = start;
        motion.speed = velocity;
        motion.flight.velocity = velocity;
        motion.flight.phase = FlightPhase::Flying {
            boost: false,
            bank: 0.,
        };
        frames(&mut app, fps / 3);
        app
    }

    fn ribbons(app: &mut App, showing: bool) -> Vec<Mesh3d> {
        let world = app.world_mut();
        let meshes: Vec<_> = world
            .query_filtered::<(&Visibility, &Mesh3d), With<FlightRibbon>>()
            .iter(world)
            .map(|(v, mesh)| {
                assert_eq!(*v != Visibility::Hidden, showing);
                mesh.clone()
            })
            .collect();
        assert_eq!(meshes.len(), 2);
        meshes
    }

    fn geometry<'a>(app: &'a App, handle: &Mesh3d) -> (&'a [[f32; 3]], f32) {
        let mesh = app
            .world()
            .resource::<Assets<Mesh>>()
            .get(&handle.0)
            .unwrap();
        let Some(VertexAttributeValues::Float32x4(flow)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("missing flow data")
        };
        let points = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap();
        assert!(points.iter().flatten().all(|x| x.is_finite()));
        (points, flow[0][1])
    }

    #[test]
    fn length_and_density_follow_distance_at_different_frame_rates() {
        for fps in [30, 60, 144] {
            for (velocity, length, opacity) in
                [(Vec3::NEG_Z * 85., 7., 0.18), (Vec3::Y * 28., 2.5, 0.06)]
            {
                let mut app = airborne(fps, velocity);
                for mesh in ribbons(&mut app, true) {
                    let (points, alpha) = geometry(&app, &mesh);
                    let center =
                        |pair: &[[f32; 3]]| (Vec3::from(pair[0]) + Vec3::from(pair[1])) * 0.5;
                    let span = center(points) - center(&points[points.len() - 2..]);
                    assert!(
                        (span - velocity.normalize() * length).length() < 0.02,
                        "{fps} FPS, span {span}"
                    );
                    assert!((alpha - opacity).abs() < 0.001, "{fps} FPS, alpha {alpha}");
                }
            }
        }
    }

    #[test]
    fn freeze_turn_switch_fade_and_reset_reuse_the_same_meshes() {
        let mut app = airborne(60, Vec3::NEG_Z * 85.);
        let handles = ribbons(&mut app, true);
        let pose = geometry(&app, &handles[0]).0.to_vec();
        app.insert_resource(Overlay::Settings);
        frames(&mut app, 5);
        assert_eq!(pose, geometry(&app, &handles[0]).0);
        app.insert_resource(Overlay::None);
        app.world_mut().resource_mut::<PlayerInput>().yaw = 1.5;
        frames(&mut app, 4);
        let (points, _) = geometry(&app, &handles[0]);
        assert!(
            points
                .windows(2)
                .all(|p| Vec3::from(p[0]).distance(Vec3::from(p[1])) < 0.8)
        );
        app.world_mut().resource_mut::<PlayerInput>().first_person = true;
        frames(&mut app, 24);
        assert_eq!(handles, ribbons(&mut app, false));
        app.world_mut().resource_mut::<PlayerInput>().first_person = false;
        app.update();
        ribbons(&mut app, false);
        frames(&mut app, 26);
        ribbons(&mut app, true);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(KeyCode::Space);
        frames(&mut app, 6);
        let (_, fading) = geometry(&app, &handles[0]);
        assert!(fading > 0. && fading < 0.16);
        frames(&mut app, 10);
        assert_eq!(handles, ribbons(&mut app, false));
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Enter);
        app.update();
        assert_eq!(handles, ribbons(&mut app, false));
    }

    #[test]
    fn blocked_boost_stops_emission() {
        let mut app = airborne(60, Vec3::NEG_Z * 85.);
        ribbons(&mut app, true);
        let world = app.world_mut();
        let pos = world
            .query_filtered::<&Transform, With<Player>>()
            .single(world)
            .unwrap()
            .translation;
        world.spawn((
            Transform::from_translation(pos + Vec3::NEG_Z * 5.),
            Collider::cuboid(10., 10., 1.),
            CollisionGroups::new(GROUP_WORLD, Group::ALL),
        ));
        let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
        keys.press(KeyCode::KeyW);
        keys.press(KeyCode::ShiftLeft);
        frames(&mut app, 30);
        assert!(app.world().resource::<PlayerMotion>().flight.is_boosted());
        ribbons(&mut app, false);
    }
}
