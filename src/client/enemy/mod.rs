//! A replenishing crowd of alien brutes with event-driven knockback and replenishment.
mod ai;
mod animate;
mod rig;

pub use ai::EnemyConfig;
pub use rig::CHEST_SOCKET_LOCAL;

use crate::{
    events::RipEvent,
    kit::Kit,
    player::Player,
    schedule::{RenderSet, ResetArena, SimSet},
};
use bevy::prelude::*;
use combat::movement::replacement;
use menu::Screen;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MonsterState {
    Stalking,
    Knocked { timer: f32 },
    BeingRipped,
    Dying,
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
        app.init_resource::<EnemyConfig>()
            .add_systems(
                FixedUpdate,
                (ai::apply_flight_knockback, ai::step_ai)
                    .chain()
                    .in_set(SimSet::Ai),
            )
            .add_systems(
                Update,
                (
                    respawn_on_reset.in_set(RenderSet::Reset),
                    replenish_on_snap
                        .run_if(in_state(Screen::Playing))
                        .in_set(RenderSet::Spawn),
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

fn respawn_on_reset(
    mut commands: Commands,
    mut events: MessageReader<ResetArena>,
    kit: Res<Kit>,
    screen: Res<State<Screen>>,
) {
    if events.read().count() == 0 {
        return;
    }
    if *screen.into_inner().get() == Screen::Playing {
        rig::spawn_all(&mut commands, kit.into_inner());
    }
}

fn replenish_on_snap(
    mut commands: Commands,
    mut events: MessageReader<RipEvent>,
    kit: Res<Kit>,
    hero: Single<&Transform, With<Player>>,
    enemies: Query<&Transform, With<Monster>>,
) {
    let kit = kit.into_inner();
    let hero_xz = hero.into_inner().translation.xz();
    let mut occupied: Vec<Vec2> = enemies.iter().map(|t| t.translation.xz()).collect();
    for ev in events.read() {
        if let RipEvent::Snapped {
            forward, ripped, ..
        } = *ev
        {
            let spot = replacement(hero_xz, forward.xz(), &occupied)
                .expect("the crowd cannot cover all 96 perimeter sites");
            rig::spawn_one(&mut commands, kit, ripped as usize, spot);
            occupied.push(spot);
        }
    }
}
