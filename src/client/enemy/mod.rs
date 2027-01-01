//! Enemy domain plugin: towering alien brutes, AI, domino physics, and animation.

mod ai;
mod animate;
mod domino;
mod rig;

pub use rig::{CHEST_SOCKET_LOCAL, MONSTER_START_Y};

use crate::{
    arena::Kit,
    schedule::{RenderSet, ResetArena, SimSet},
};
use bevy::prelude::*;
use menu::Screen;

pub const WINDUP_TIME: f32 = 0.68;
pub const SWIPE_TIME: f32 = 0.42;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MonsterState {
    Stalking,
    Windup { timer: f32 },
    Swiping { timer: f32, hit_player: bool },
    BeingRipped,
    Launched { timer: f32 },
    Dying { timer: f32 },
}

#[derive(Component)]
pub struct Monster {
    pub state: MonsterState,
    pub palette: usize,
    pub speed: f32,
    pub yaw: f32,
    pub phase: f32,
    pub flank: f32,
    pub has_arm: bool,
    pub chest_arm_root: Entity,
    pub arm_target: Entity,
    pub socket_core: Entity,
    pub left_leg: Entity,
    pub right_leg: Entity,
    pub domino_cooldown: f32,
}

impl Monster {
    #[must_use]
    pub fn is_live(&self) -> bool {
        self.has_arm && !matches!(self.state, MonsterState::Dying { .. })
    }

    #[must_use]
    pub fn can_be_ripped(&self) -> bool {
        self.has_arm
            && !matches!(
                self.state,
                MonsterState::BeingRipped | MonsterState::Dying { .. }
            )
    }
}

#[derive(Component)]
pub struct ArmTarget {
    pub monster: Entity,
}

pub struct EnemyPlugin;

impl Plugin for EnemyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, ai::step_ai.in_set(SimSet::Ai))
            .add_systems(
                FixedUpdate,
                (domino::resolve_domino_collisions, cleanup_orphan_targets)
                    .in_set(SimSet::PostPhysics),
            )
            .add_systems(
                Update,
                (
                    reset_enemies,
                    animate::animate_monsters
                        .run_if(in_state(Screen::Playing))
                        .in_set(RenderSet::Animate),
                ),
            );
    }
}

type EnemyEntities = Or<(With<Monster>, With<ArmTarget>)>;

fn reset_enemies(
    mut commands: Commands,
    mut events: MessageReader<ResetArena>,
    kit: Res<Kit>,
    existing: Query<Entity, EnemyEntities>,
) {
    if events.read().next().is_none() {
        return;
    }
    for entity in &existing {
        commands.entity(entity).despawn();
    }
    rig::spawn_all(&mut commands, kit.into_inner());
}

fn cleanup_orphan_targets(
    mut commands: Commands,
    targets: Query<(Entity, &ArmTarget)>,
    monsters: Query<(), With<Monster>>,
) {
    for (id, target) in &targets {
        if !monsters.contains(target.monster) {
            commands.entity(id).despawn();
        }
    }
}
