//! A replenishing crowd of alien brutes with event-driven knockback and replenishment.
mod ai;
mod animate;
pub(crate) mod kagune;
mod rig;

pub use ai::EnemyConfig;
pub use kagune::CrystalKagune;
pub use rig::CHEST_SOCKET_LOCAL;

use crate::{
    city::CityWorld,
    events::RipEvent,
    kit::Kit,
    player::{PLAYER_START, Player},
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
    (kit, city, screen): (Res<Kit>, Res<CityWorld>, Res<State<Screen>>),
) {
    let Some(reset) = events.read().last() else {
        return;
    };
    if *screen.into_inner().get() == Screen::Playing {
        let center = reset.from.map_or(PLAYER_START, |saved| saved.position);
        rig::spawn_all(
            &mut commands,
            kit.into_inner(),
            city.into_inner(),
            center.xz(),
        );
    }
}

fn replenish_on_snap(
    mut commands: Commands,
    mut events: MessageReader<RipEvent>,
    (kit, city): (Res<Kit>, Res<CityWorld>),
    hero: Single<&Transform, With<Player>>,
    enemies: Query<&Transform, With<Monster>>,
) {
    let kit = kit.into_inner();
    let city = city.into_inner();
    let hero_xz = hero.into_inner().translation.xz();
    let mut occupied: Vec<Vec2> = enemies.iter().map(|t| t.translation.xz()).collect();
    for ev in events.read() {
        if let RipEvent::Snapped {
            forward, ripped, ..
        } = *ev
        {
            let spot = find_open_replacement(city, hero_xz, forward.xz(), &occupied);
            rig::spawn_one(&mut commands, kit, ripped as usize, spot);
            occupied.push(spot);
        }
    }
}

fn find_open_replacement(city: &CityWorld, hero: Vec2, forward: Vec2, occupied: &[Vec2]) -> Vec2 {
    let mut blocked = occupied.to_vec();
    for _ in 0..32_u8 {
        let Some(candidate) = replacement(hero, forward, &blocked) else {
            break;
        };
        if !city.segment_hits_building(hero, candidate, 1.3) {
            return candidate;
        }
        blocked.push(candidate);
    }
    // If the player is in a narrow street canyon where 34 m rings hit buildings, pick the best
    // clear street/plaza spot closer along an unobstructed line of sight.
    for radius in [24.0_f32, 16.0, 11.0] {
        let mut best = None;
        let mut best_rank = f32::NEG_INFINITY;
        for i in 0..48_u16 {
            let dir = Vec2::from_angle(f32::from(i) * std::f32::consts::TAU / 48.);
            let spot = hero + dir * radius;
            let clearance = occupied
                .iter()
                .map(|p| spot.distance(*p))
                .fold(12., f32::min);
            if clearance < 2.2 || city.segment_hits_building(hero, spot, 1.2) {
                continue;
            }
            let rank = clearance - 16. * dir.dot(forward);
            if rank > best_rank {
                best_rank = rank;
                best = Some(spot);
            }
        }
        if let Some(spot) = best {
            return spot;
        }
    }
    replacement(hero, forward, occupied).expect("the crowd cannot cover all 96 ring sites")
}
