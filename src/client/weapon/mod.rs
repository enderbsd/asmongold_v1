//! Weapon domain plugin: 2-segment physics alien chest-arms, 3-phase rips, combos, and impacts.

mod impact;
mod rip;
mod spawn;
mod targeting;
mod wield;

use crate::{
    audio::PlaySfx,
    enemy::Monster,
    hud::{CombatCallout, HitRegistered},
    player::{CameraKick, Player},
    schedule::{HitstopRequest, ResetArena, SimSet},
    vfx::{SpawnBurst, SpawnShockwave},
};
use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use combat::{ComboState, SwingPose};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ArmState {
    Wielded,
    Thrown { grace: f32 },
    Loose,
}

#[derive(Component)]
pub struct ArmUpper {
    pub forearm: Entity,
    pub state: ArmState,
}

#[derive(Component)]
pub struct ArmForearm {
    pub state: ArmState,
    pub hit_cooldowns: HashMap<Entity, f32>,
    pub prev_tip: Option<Vec3>,
    pub fresh_timer: f32,
}

#[derive(Component)]
pub struct ArmSegment;

#[derive(Clone, Copy, Debug)]
pub struct RipState {
    pub monster: Entity,
    pub progress: f32,
    pub spark_timer: f32,
}

#[derive(Resource, Default)]
pub struct WeaponState {
    pub combo: ComboState,
    pub swing_pose: SwingPose,
    pub rip: Option<RipState>,
    pub held_arm: Option<(Entity, Entity)>,
    pub prev_grip_target: Option<Vec3>,
    pub targeted_monster: Option<Entity>,
    pub targeted_loose_arm: Option<Entity>,
}

pub(crate) type UpperMutQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut ArmUpper,
        &'static mut GravityScale,
        &'static mut CollisionGroups,
        &'static mut Velocity,
    ),
    Without<ArmForearm>,
>;

pub(crate) type ForearmMutQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut ArmForearm,
        &'static mut GravityScale,
        &'static mut CollisionGroups,
        &'static mut Velocity,
    ),
    Without<ArmUpper>,
>;

#[derive(bevy::ecs::system::SystemParam)]
pub struct CombatWorld<'w, 's> {
    pub player: Single<'w, 's, &'static Transform, (With<Player>, Without<Monster>)>,
    pub monsters: Query<
        'w,
        's,
        (
            Entity,
            &'static mut Monster,
            &'static Transform,
            &'static mut LockedAxes,
            &'static mut ExternalImpulse,
        ),
    >,
    pub uppers: UpperMutQuery<'w, 's>,
    pub forearms: ForearmMutQuery<'w, 's>,
    pub vis: Query<'w, 's, &'static mut Visibility>,
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct CombatOutputs<'w> {
    pub bursts: MessageWriter<'w, SpawnBurst>,
    pub rings: MessageWriter<'w, SpawnShockwave>,
    pub sfx: MessageWriter<'w, PlaySfx>,
    pub kicks: MessageWriter<'w, CameraKick>,
    pub hitstop: MessageWriter<'w, HitstopRequest>,
    pub hits: MessageWriter<'w, HitRegistered>,
    pub callouts: MessageWriter<'w, CombatCallout>,
}

pub struct WeaponPlugin;

impl Plugin for WeaponPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WeaponState>()
            .add_systems(
                FixedUpdate,
                targeting::update_targets.in_set(SimSet::Targeting),
            )
            .add_systems(FixedUpdate, wield::combat_step.in_set(SimSet::Combat))
            .add_systems(
                FixedUpdate,
                wield::drive_wielded_arm.in_set(SimSet::PhysicsDrive),
            )
            .add_systems(
                FixedUpdate,
                (impact::resolve_arm_impacts, wield::emit_claw_trails)
                    .chain()
                    .in_set(SimSet::PostPhysics),
            )
            .add_systems(Update, reset_weapons);
    }
}

fn reset_weapons(
    mut commands: Commands,
    mut events: MessageReader<ResetArena>,
    mut weapon: ResMut<WeaponState>,
    arms: Query<Entity, With<ArmSegment>>,
) {
    if events.read().next().is_none() {
        return;
    }
    for entity in &arms {
        commands.entity(entity).despawn();
    }
    *weapon = WeaponState::default();
}
