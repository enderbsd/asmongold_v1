//! Translate domain gameplay events and continuous flight state into VFX spawn messages.

use super::{SpawnBurst, SpawnLevitate, SpawnShockwave};
use crate::{
    events::{BlitzHitEvent, DashEvent, FlightEvent, RipEvent},
    kit::{ICHOR, LIGHT, OFFWHITE, SAND},
    player::{Player, PlayerMotion},
    schedule::MatchState,
};
use bevy::{ecs::system::SystemParam, prelude::*};
use combat::FinisherKind;

#[derive(SystemParam)]
pub struct DomainEvents<'w, 's> {
    flight: MessageReader<'w, 's, FlightEvent>,
    dash: MessageReader<'w, 's, DashEvent>,
    blitz: MessageReader<'w, 's, BlitzHitEvent>,
    rip: MessageReader<'w, 's, RipEvent>,
}

#[derive(SystemParam)]
pub struct VfxWriters<'w> {
    bursts: MessageWriter<'w, SpawnBurst>,
    levitate: MessageWriter<'w, SpawnLevitate>,
    shockwaves: MessageWriter<'w, SpawnShockwave>,
}

fn emit_flight_event(ev: FlightEvent, out: &mut VfxWriters<'_>) {
    match ev {
        FlightEvent::ChargeStarted { at } => {
            out.levitate.write(SpawnLevitate {
                at: at.with_y(0.05),
                radius: 2.6,
                count: 10,
            });
            out.shockwaves.write(SpawnShockwave {
                at: at.with_y(0.05),
                max_radius: 3.4,
                color: OFFWHITE,
                shards: 18,
            });
        }
        FlightEvent::ChargePulse { at, progress } => {
            out.shockwaves.write(SpawnShockwave {
                at: at.with_y(0.06),
                max_radius: 4.2 + 1.8 * progress,
                color: LIGHT,
                shards: 22,
            });
        }
        FlightEvent::TakeoffBoom { at, .. } => {
            out.shockwaves.write(SpawnShockwave {
                at: at.with_y(0.08),
                max_radius: 9.5,
                color: LIGHT,
                shards: 28,
            });
            out.shockwaves.write(SpawnShockwave {
                at: at.with_y(0.06),
                max_radius: 7.0,
                color: OFFWHITE,
                shards: 20,
            });
            out.bursts.write(SpawnBurst {
                at: at.with_y(0.18),
                normal: Vec3::Y,
                color: SAND,
                count: 32,
                speed: 12.5,
            });
        }
        FlightEvent::Landed { at, heavy, .. } => {
            out.shockwaves.write(SpawnShockwave {
                at: at.with_y(0.06),
                max_radius: if heavy { 6.6 } else { 3.2 },
                color: if heavy { OFFWHITE } else { SAND },
                shards: if heavy { 24 } else { 16 },
            });
            out.bursts.write(SpawnBurst {
                at: at.with_y(0.14),
                normal: Vec3::Y,
                color: SAND,
                count: if heavy { 24 } else { 10 },
                speed: if heavy { 9.5 } else { 5.0 },
            });
        }
    }
}

fn emit_rip_event(ev: RipEvent, out: &mut VfxWriters<'_>) {
    match ev {
        RipEvent::Snapped {
            socket, forward, ..
        } => {
            out.bursts.write(SpawnBurst {
                at: socket,
                normal: -forward + Vec3::Y * 0.3,
                color: ICHOR,
                count: 18,
                speed: 9.,
            });
        }
        RipEvent::Impact {
            kind,
            at,
            linear,
            particles,
            ..
        } => {
            out.bursts.write(SpawnBurst {
                at,
                normal: linear.normalize_or_zero(),
                color: if kind == FinisherKind::Hammer {
                    SAND
                } else {
                    OFFWHITE
                },
                count: particles,
                speed: 8. + linear.length() * 0.32,
            });
        }
        RipEvent::Grabbed | RipEvent::Struggled | RipEvent::ArmReleased => {}
    }
}

pub fn react_to_events(
    (state, motion, time): (Res<MatchState>, Res<PlayerMotion>, Res<Time<Virtual>>),
    player: Single<&Transform, With<Player>>,
    mut pebble_timer: Local<f32>,
    mut events: DomainEvents<'_, '_>,
    mut out: VfxWriters<'_>,
) {
    let state = state.into_inner();
    if state.reset {
        *pebble_timer = 0.;
    }
    if !state.active {
        return;
    }
    for ev in events.flight.read() {
        emit_flight_event(*ev, &mut out);
    }
    for dash in events.dash.read() {
        out.bursts.write(SpawnBurst {
            at: dash.at.with_y(0.14),
            normal: Vec3::new(-dash.dir.x, 0.45, -dash.dir.y).normalize_or_zero(),
            color: SAND,
            count: 8,
            speed: 5.5,
        });
    }
    for hit in events.blitz.read() {
        out.bursts.write(SpawnBurst {
            at: hit.at,
            normal: hit.dir,
            color: SAND,
            count: 14,
            speed: 9.0,
        });
    }
    for ev in events.rip.read() {
        emit_rip_event(*ev, &mut out);
    }
    if motion.into_inner().flight.is_charging_committed() {
        *pebble_timer -= time.into_inner().delta_secs().min(0.05);
        if *pebble_timer <= 0. {
            *pebble_timer = 0.065;
            out.levitate.write(SpawnLevitate {
                at: player.into_inner().translation.with_y(0.04),
                radius: 2.9,
                count: 4,
            });
        }
    } else {
        *pebble_timer = 0.;
    }
}
