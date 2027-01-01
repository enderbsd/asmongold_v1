//! A replenishing crowd of non-attacking alien brutes.
mod ai;
mod animate;
mod rig;

use crate::{
    arena::Kit,
    schedule::{RenderSet, ResetArena, SimSet},
};
use bevy::prelude::*;
use menu::Screen;
pub use rig::CHEST_SOCKET_LOCAL;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MonsterState {
    Stalking,
    Knocked { timer: f32 },
    BeingRipped,
    Dying,
}

#[derive(Message, Clone, Copy, Debug)]
pub struct BlastMonsters {
    pub origin: Vec3,
    pub radius: f32,
    pub force: f32,
    pub lift: f32,
}

#[derive(Component)]
pub struct Monster {
    pub state: MonsterState,
    speed: f32,
    yaw: f32,
    phase: f32,
    flank: f32,
    pub chest_arm_root: Entity,
    torso: Entity,
    socket_core: Entity,
    left_leg: Entity,
    right_leg: Entity,
}

pub struct EnemyPlugin;

impl Plugin for EnemyPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<BlastMonsters>()
            .add_systems(
                FixedUpdate,
                (ai::apply_flight_knockback, ai::step_ai)
                    .chain()
                    .in_set(SimSet::Ai),
            )
            .add_systems(
                Update,
                (
                    reset_enemies.in_set(RenderSet::Reset),
                    animate::clear_sightline
                        .run_if(in_state(Screen::Playing))
                        .in_set(RenderSet::Animate),
                    animate::animate_monsters
                        .run_if(in_state(Screen::Playing))
                        .in_set(RenderSet::Animate),
                ),
            );
    }
}

pub fn replace(commands: &mut Commands, kit: &Kit, index: usize, spot: Vec2) {
    rig::spawn_one(commands, kit, index, spot);
}

fn reset_enemies(
    mut commands: Commands,
    mut events: MessageReader<ResetArena>,
    kit: Res<Kit>,
    screen: Res<State<Screen>>,
    existing: Query<Entity, With<Monster>>,
) {
    if events.read().count() == 0 {
        return;
    }
    for entity in &existing {
        commands.entity(entity).despawn();
    }
    if *screen.into_inner().get() == Screen::Playing {
        rig::spawn_all(&mut commands, kit.into_inner());
    }
}
