//! One committed chest-arm removal per click.
mod choreography;
mod rip;
mod targeting;

use crate::{
    enemy::Monster,
    schedule::{RenderSet, ResetArena, SimSet, fighting},
};
use bevy::prelude::*;
use combat::{FinisherDeck, HZ};
pub use rip::Action;

#[derive(Resource, Default)]
pub struct RipState {
    pub deck: FinisherDeck,
    pub active: Option<Action>,
    pub target: Option<Entity>,
}

#[derive(Component)]
struct Detached;

#[derive(Component)]
struct Lifetime(u16);

impl Lifetime {
    fn new() -> Self {
        Self(3 * HZ)
    }
}

pub struct RipPlugin;

impl Plugin for RipPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RipState>()
            .add_systems(Update, reset.in_set(RenderSet::Reset))
            .add_systems(
                Update,
                (targeting::select, rip::step)
                    .chain()
                    .in_set(RenderSet::Sequence)
                    .run_if(fighting),
            )
            .add_systems(FixedUpdate, expire.in_set(SimSet::Ai));
    }
}

fn expire(mut commands: Commands, mut objects: Query<(Entity, &mut Lifetime)>) {
    for (entity, mut lifetime) in &mut objects {
        lifetime.0 -= 1;
        if lifetime.0 == 0 {
            commands.entity(entity).despawn();
        }
    }
}

fn reset(
    mut commands: Commands,
    mut events: MessageReader<ResetArena>,
    mut state: ResMut<RipState>,
    props: Query<Entity, (With<Detached>, Without<Monster>)>,
) {
    if events.read().count() == 0 {
        return;
    }
    for entity in &props {
        commands.entity(entity).despawn();
    }
    *state = RipState::default();
}
