//! The same chest-arm entity stretches, comes free, then becomes a loose physics prop.
use super::{Detached, Lifetime, RipState};
use crate::{
    arena::{ICHOR, Kit},
    audio::{PlaySfx, Sfx},
    enemy::{self, Monster, MonsterState},
    physics::{GROUP_DEBRIS, GROUP_WORLD},
    player::{CameraKick, Player, PlayerInput, PlayerMotion},
    schedule::MatchState,
    vfx::SpawnBurst,
};
use bevy::{ecs::system::SystemParam, prelude::*, time::Real};
use bevy_rapier3d::prelude::*;
use combat::{FinisherDeck, FinisherKind, RipPhase, RipSequence, movement::replacement};

#[derive(Clone, Copy)]
pub struct Action {
    pub victim: Entity,
    pub kind: FinisherKind,
    pub stand: Vec3,
    pub clock: RipSequence,
    pub forward: Vec3,
    pub(super) arm: Entity,
    pub(super) body: Transform,
    pub side: f32,
}

#[derive(SystemParam)]
pub struct Scene<'w, 's> {
    hero: Single<'w, 's, &'static Transform, With<Player>>,
    enemies: Query<'w, 's, (Entity, &'static mut Monster, &'static Transform)>,
    kit: Res<'w, Kit>,
    kicks: MessageWriter<'w, CameraKick>,
    bursts: MessageWriter<'w, SpawnBurst>,
    sfx: MessageWriter<'w, PlaySfx>,
}

fn grab(
    commands: &mut Commands,
    scene: &mut Scene<'_, '_>,
    victim: Entity,
    input: &PlayerInput,
    deck: &mut FinisherDeck,
) -> Option<Action> {
    let (_, mut monster, pose) = scene.enemies.get_mut(victim).ok()?;
    if monster.state != MonsterState::Stalking {
        return None;
    }
    let forward = (pose.translation - scene.hero.translation)
        .with_y(0.)
        .try_normalize()?;
    let body = Transform::from_translation(pose.translation).looking_to(-forward, Vec3::Y);
    monster.state = MonsterState::BeingRipped;
    commands
        .entity(victim)
        .insert((body, Velocity::zero(), GravityScale(0.), LockedAxes::all()));
    scene.sfx.write(PlaySfx::new(Sfx::Grab, 0.94, 1.));
    Some(Action {
        kind: deck.draw(),
        victim,
        arm: monster.chest_arm_root,
        body,
        forward,
        side: if input.left_shoulder { -1. } else { 1. },
        stand: body.translation - forward * 1.85,
        clock: RipSequence::default(),
    })
}

fn snap(commands: &mut Commands, scene: &mut Scene<'_, '_>, rip: Action, state: &mut MatchState) {
    let (_, mut victim, _) = scene.enemies.get_mut(rip.victim).expect("locked victim");
    victim.state = MonsterState::Dying;
    commands
        .entity(rip.victim)
        .insert(CollisionGroups::new(GROUP_DEBRIS, GROUP_WORLD));
    commands
        .entity(rip.arm)
        .remove::<ChildOf>()
        .insert((Detached, rip.arm_pose()));
    scene.bursts.write(SpawnBurst {
        at: rip.socket().translation,
        normal: -rip.forward + Vec3::Y * 0.3,
        color: ICHOR,
        count: 18,
        speed: 9.,
    });
    scene.kicks.write(CameraKick::new(-rip.forward, 0.15, 2.2));
    scene.sfx.write(PlaySfx::new(Sfx::Rip, 0.88, 1.12));
    state.ripped = state.ripped.saturating_add(1);
    let occupied: Vec<_> = scene
        .enemies
        .iter()
        .map(|(_, _, t)| t.translation.xz())
        .collect();
    let spot = replacement(scene.hero.translation.xz(), rip.forward.xz(), &occupied)
        .expect("the crowd cannot cover all 96 perimeter sites");
    enemy::replace(commands, &scene.kit, state.ripped as usize, spot);
}

fn discard(commands: &mut Commands, rip: Action) {
    let rip = Action {
        clock: rip.clock.through(rip.kind.discard()),
        ..rip
    };
    let toss = match rip.kind {
        FinisherKind::DoublePalm => Vec3::new(0., -4., 0.),
        FinisherKind::Backhand => Vec3::new(-11., 5., 3.),
        _ => Vec3::new(-8.5, 3.8, 2.),
    };
    commands.entity(rip.arm).insert((
        rip.arm_pose(),
        Lifetime::new(),
        RigidBody::Dynamic,
        Collider::compound(vec![(
            Vec3::new(0., 0., -0.84),
            Quat::IDENTITY,
            Collider::capsule_z(0.7, 0.17),
        )]),
        CollisionGroups::new(GROUP_DEBRIS, GROUP_WORLD),
        Velocity {
            linear: rip.vector(toss),
            angular: (Vec3::Y * 9. + rip.forward * 5.) * rip.side,
        },
        Restitution::coefficient(0.32),
        Ccd::enabled(),
    ));
}

pub fn step(
    mut commands: Commands,
    mut state: ResMut<MatchState>,
    mut rip: ResMut<RipState>,
    (mut controls, motion): (ResMut<PlayerInput>, Res<PlayerMotion>),
    (real, mut world): (Res<Time<Real>>, ResMut<Time<Virtual>>),
    mut scene: Scene,
) {
    if !state.active || state.reset {
        return;
    }
    let pressed = controls.actions.take_lmb();
    let Some(mut action) = rip.active else {
        if pressed
            && !motion.into_inner().flight.blocks_combat()
            && let Some(victim) = rip.target
        {
            rip.active = grab(&mut commands, &mut scene, victim, &controls, &mut rip.deck);
            rip.target = None;
        }
        return;
    };
    action.clock.advance(real.into_inner().delta());
    let clock = action.clock;
    world.set_relative_speed(clock.speed());
    if clock.entered(RipPhase::Struggle) {
        scene.sfx.write(PlaySfx::new(Sfx::Strain, 1., 0.8));
    }
    if clock.entered(RipPhase::Snap) {
        snap(&mut commands, &mut scene, action, &mut state);
    }
    let release = action.kind.discard();
    if release == RipPhase::Strike && clock.entered(release) {
        discard(&mut commands, action);
    }
    if clock.entered(RipPhase::Impact) {
        impact(&mut commands, &mut scene, action);
        if release == RipPhase::Impact {
            discard(&mut commands, action);
        }
    }
    if clock.entered(release) {
        scene.sfx.write(PlaySfx::new(Sfx::Release, 1.15, 0.58));
    } else if clock.phase() == RipPhase::Windup
        || (clock.phase() == RipPhase::Strike && release == RipPhase::Impact)
    {
        commands.entity(action.arm).insert(action.arm_pose());
    }
    rip.active = (clock.phase() != RipPhase::Complete).then_some(action);
}

fn impact(commands: &mut Commands, scene: &mut Scene<'_, '_>, action: Action) {
    let spec = action.kind.spec();
    let linear = action.vector(spec.launch);
    // Spin is an axial vector, so reflection also reverses its sign.
    let angular = action.vector(spec.spin) * action.side;
    let mut target = commands.entity(action.victim);
    target.insert((
        Lifetime::new(),
        GravityScale(1.),
        LockedAxes::empty(),
        Velocity { linear, angular },
    ));
    if action.kind == FinisherKind::Hammer {
        target.insert(Restitution::coefficient(0.95));
    }
    scene
        .kicks
        .write(CameraKick::new(-linear.normalize(), spec.kick, 5.5));
    scene
        .sfx
        .write(PlaySfx::new(Sfx::Strike(action.kind), 1., 1.25));
    scene.bursts.write(SpawnBurst {
        at: action.contact(),
        normal: linear.normalize(),
        color: if action.kind == FinisherKind::Hammer {
            crate::arena::SAND
        } else {
            crate::arena::OFFWHITE
        },
        count: spec.particles,
        speed: 8. + linear.length() * 0.32,
    });
}
