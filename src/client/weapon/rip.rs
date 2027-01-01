//! The same chest-arm entity stretches, comes free, then becomes a loose physics prop.
use super::{Detached, Lifetime, RipState};
use crate::{
    arena::{ICHOR, Kit},
    audio::{PlaySfx, Sfx},
    enemy::{self, CHEST_SOCKET_LOCAL, Monster, MonsterState},
    physics::{GROUP_DEBRIS, GROUP_WORLD},
    player::{CameraKick, Player, PlayerInput, PlayerMotion},
    schedule::MatchState,
    vfx::SpawnBurst,
};
use bevy::{ecs::system::SystemParam, prelude::*, time::Real};
use bevy_rapier3d::prelude::*;
use combat::{RipPhase, RipSequence, movement::replacement};

#[derive(Clone, Copy)]
pub struct Action {
    pub victim: Entity,
    pub stand: Vec3,
    pub clock: RipSequence,
    pub forward: Vec3,
    arm: Entity,
    body: Transform,
    side: f32,
}

impl Action {
    pub fn lean(self) -> Transform {
        let tension = self.clock.tension();
        Transform::from_xyz(0., -0.07 * tension, -0.11 * tension)
            .with_rotation(Quat::from_rotation_x(-0.28 * tension))
    }

    pub fn attached(self) -> Transform {
        let tension = self.clock.tension();
        Transform::from_translation(CHEST_SOCKET_LOCAL)
            .with_rotation(Quat::from_euler(
                EulerRot::YXZ,
                -self.side * 0.48 * self.clock.grip(),
                -0.52 + 0.32 * tension,
                0.,
            ))
            .with_scale(Vec3::new(
                1. - 0.16 * tension,
                1. - 0.16 * tension,
                1. + 0.53 * tension,
            ))
    }

    fn socket(self) -> Transform {
        self.body * self.lean() * self.attached()
    }

    fn arm_pose(self) -> Transform {
        let mut pose = self.socket();
        let u = self.clock.flight();
        let across = self.forward.cross(Vec3::Y) * self.side;
        pose.translation += (-self.forward * 0.41 + across * 0.51 - Vec3::Y * 0.17) * u;
        pose.rotation = Quat::from_rotation_y(self.side * 1.95 * u) * pose.rotation;
        pose.scale = pose.scale.lerp(Vec3::ONE, u);
        pose
    }

    pub fn grip(self) -> Vec3 {
        self.arm_pose()
            .transform_point(Vec3::new(0., -0.035, -0.42))
    }

    pub fn focus(self) -> Vec3 {
        self.grip().lerp(self.socket().translation, 0.42) + Vec3::Y * 0.16
    }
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
        victim,
        arm: monster.chest_arm_root,
        body,
        forward,
        side: if input.left_shoulder { -1. } else { 1. },
        stand: body.translation - forward * 2.15,
        clock: RipSequence::default(),
    })
}

fn snap(commands: &mut Commands, scene: &mut Scene<'_, '_>, rip: Action, state: &mut MatchState) {
    let (_, mut victim, _) = scene.enemies.get_mut(rip.victim).expect("locked victim");
    victim.state = MonsterState::Dying;
    let world_only = CollisionGroups::new(GROUP_DEBRIS, GROUP_WORLD);
    commands.entity(rip.victim).insert((
        Lifetime::new(),
        GravityScale(1.),
        LockedAxes::empty(),
        world_only,
        Velocity {
            linear: rip.forward * 17. + Vec3::Y * 7.4,
            angular: Vec3::Y.cross(rip.forward) * 10. + Vec3::Y * 3.,
        },
    ));
    commands
        .entity(rip.arm)
        .remove::<ChildOf>()
        .insert((Detached, rip.arm_pose()));
    scene.bursts.write(SpawnBurst {
        at: rip.socket().translation,
        normal: -rip.forward,
        color: ICHOR,
        count: 34,
        speed: 9.,
    });
    scene.kicks.write(CameraKick::new(-rip.forward, 0.24, 3.5));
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
    let across = rip.forward.cross(Vec3::Y) * rip.side;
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
            linear: across * 8.5 + Vec3::Y * 3.8 + rip.forward * 2.,
            angular: Vec3::Y * 9. + rip.forward * 5.,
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
            rip.active = grab(&mut commands, &mut scene, victim, &controls);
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
    if clock.entered(RipPhase::Release) {
        discard(&mut commands, action);
        scene.sfx.write(PlaySfx::new(Sfx::Release, 1., 0.85));
    } else if matches!(clock.phase(), RipPhase::Flight) {
        commands.entity(action.arm).insert(action.arm_pose());
    }
    rip.active = (clock.phase() != RipPhase::Complete).then_some(action);
}
