//! Large articulated alien monsters (~2.35 m tall) with one special center-chest arm each.
use crate::{
    Player, Session, audio,
    scene::{
        Burst, EYE_GOLD, GROUP_ARM_TARGET, GROUP_MONSTER, ICHOR, INK, Kit, MONSTER_PALETTES,
        OFFWHITE, ORANGE, PrevPose, SOCKET_DARK, STEEL, VisualRoot, YELLOW,
    },
};
use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use combat::{DOMINO_MIN_SPEED, EDGE, MONSTER_COUNT, MONSTER_MASS, STEP, spawn_positions};

pub const MONSTER_HALF_H: f32 = 0.68;
pub const MONSTER_RADIUS: f32 = 0.48;
pub const MONSTER_START_Y: f32 = MONSTER_HALF_H + MONSTER_RADIUS + 0.02;
pub const CHEST_SOCKET_LOCAL: Vec3 = Vec3::new(0., 0.24, -0.46);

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

pub fn spawn_all(commands: &mut Commands, kit: &Kit) {
    let spots = spawn_positions(MONSTER_COUNT);
    for (index, spot) in spots.into_iter().enumerate() {
        spawn_one(commands, kit, index, spot);
    }
}

fn spawn_piece(
    commands: &mut Commands,
    kit: &Kit,
    parent: Entity,
    mesh: &Handle<Mesh>,
    paint: u32,
    pose: Transform,
) -> Entity {
    commands
        .spawn((kit.part(mesh, paint, pose), ChildOf(parent)))
        .id()
}

fn part_pose(pos: [f32; 3], size: [f32; 3], rot: Quat) -> Transform {
    Transform::from_translation(pos.into())
        .with_rotation(rot)
        .with_scale(size.into())
}

fn spawn_head_features(commands: &mut Commands, kit: &Kit, visual: Entity, crest: u32) {
    for side in [-1., 1.] {
        for (mesh, paint, pos, size, roll) in [
            (
                &kit.stone,
                crest,
                [side * 0.64, 0.48, 0.04],
                [0.24, 0.28, 0.30],
                -side * 0.3,
            ),
            (
                &kit.cube,
                OFFWHITE,
                [side * 0.36, 1.38, -0.02],
                [0.14, 0.38, 0.15],
                -side * 0.42,
            ),
            (
                &kit.cube,
                INK,
                [side * 0.22, 1.03, -0.47],
                [0.30, 0.18, 0.06],
                side * 0.26,
            ),
            (
                &kit.cube,
                EYE_GOLD,
                [side * 0.21, 1.01, -0.505],
                [0.16, 0.09, 0.03],
                side * 0.26,
            ),
            (
                &kit.cube,
                OFFWHITE,
                [side * 0.18, 0.80, -0.50],
                [0.08, 0.14, 0.04],
                -side * 0.12,
            ),
        ] {
            spawn_piece(
                commands,
                kit,
                visual,
                mesh,
                paint,
                part_pose(pos, size, Quat::from_rotation_z(roll)),
            );
        }
    }
}

fn spawn_body_and_head(
    commands: &mut Commands,
    kit: &Kit,
    visual: Entity,
    skin: u32,
    crest: u32,
) -> Entity {
    for (mesh, paint, pos, size, rot) in [
        (
            &kit.cube,
            skin,
            [0., 0.14, 0.04],
            [1.08, 0.96, 0.80],
            Quat::IDENTITY,
        ),
        (
            &kit.cube,
            crest,
            [0., 0.56, 0.14],
            [1.24, 0.36, 0.72],
            Quat::IDENTITY,
        ),
        (
            &kit.cube,
            INK,
            [0., -0.34, 0.02],
            [0.84, 0.28, 0.64],
            Quat::IDENTITY,
        ),
        (
            &kit.cube,
            skin,
            [0., 0.94, -0.10],
            [0.84, 0.58, 0.72],
            Quat::IDENTITY,
        ),
        (
            &kit.cube,
            crest,
            [0., 1.24, 0.02],
            [0.64, 0.16, 0.64],
            Quat::IDENTITY,
        ),
        (
            &kit.cube,
            INK,
            [0., 0.78, -0.46],
            [0.54, 0.16, 0.06],
            Quat::IDENTITY,
        ),
    ] {
        spawn_piece(
            commands,
            kit,
            visual,
            mesh,
            paint,
            part_pose(pos, size, rot),
        );
    }
    spawn_head_features(commands, kit, visual, crest);
    spawn_piece(
        commands,
        kit,
        visual,
        &kit.cylinder,
        SOCKET_DARK,
        part_pose(
            CHEST_SOCKET_LOCAL.into(),
            [0.24, 0.14, 0.24],
            Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
        ),
    );
    spawn_piece(
        commands,
        kit,
        visual,
        &kit.stone,
        ICHOR,
        part_pose(
            (CHEST_SOCKET_LOCAL + Vec3::new(0., 0., -0.04)).into(),
            [0.15, 0.15, 0.09],
            Quat::IDENTITY,
        ),
    )
}

fn spawn_leg(commands: &mut Commands, kit: &Kit, parent: Entity, crest: u32, side: f32) -> Entity {
    let hip = commands
        .spawn((
            Transform::from_xyz(side * 0.30, -0.42, 0.),
            Visibility::Inherited,
            ChildOf(parent),
        ))
        .id();
    spawn_piece(
        commands,
        kit,
        hip,
        &kit.cube,
        crest,
        part_pose([0., -0.26, 0.], [0.28, 0.52, 0.36], Quat::IDENTITY),
    );
    spawn_piece(
        commands,
        kit,
        hip,
        &kit.cube,
        INK,
        part_pose([0., -0.58, -0.06], [0.30, 0.22, 0.46], Quat::IDENTITY),
    );
    hip
}

fn spawn_chest_arm(
    commands: &mut Commands,
    kit: &Kit,
    visual: Entity,
    skin: u32,
    crest: u32,
) -> Entity {
    let chest_arm_root = commands
        .spawn((
            Transform::from_translation(CHEST_SOCKET_LOCAL),
            Visibility::Inherited,
            ChildOf(visual),
        ))
        .id();
    for (mesh, paint, pos, size) in [
        (&kit.cube, crest, [0., -0.04, -0.34], [0.26, 0.26, 0.68]),
        (&kit.cube, ICHOR, [0., 0.0, -0.28], [0.30, 0.10, 0.18]),
        (&kit.stone, STEEL, [0., -0.06, -0.68], [0.19, 0.19, 0.19]),
    ] {
        spawn_piece(
            commands,
            kit,
            chest_arm_root,
            mesh,
            paint,
            part_pose(pos, size, Quat::IDENTITY),
        );
    }
    let forearm_vis = commands
        .spawn((
            Transform::from_xyz(0., -0.06, -0.68).with_rotation(Quat::from_rotation_x(0.32)),
            Visibility::Inherited,
            ChildOf(chest_arm_root),
        ))
        .id();
    spawn_piece(
        commands,
        kit,
        forearm_vis,
        &kit.cube,
        skin,
        part_pose([0., 0.02, -0.38], [0.32, 0.30, 0.72], Quat::IDENTITY),
    );
    spawn_piece(
        commands,
        kit,
        forearm_vis,
        &kit.cube,
        INK,
        part_pose([0., 0.04, -0.74], [0.38, 0.34, 0.26], Quat::IDENTITY),
    );
    for (cx, cy, roll) in [(-0.14, 0.08, 0.25), (0.0, 0.12, 0.), (0.14, 0.08, -0.25)] {
        spawn_piece(
            commands,
            kit,
            forearm_vis,
            &kit.cube,
            YELLOW,
            part_pose(
                [cx, cy, -0.96],
                [0.09, 0.11, 0.32],
                Quat::from_rotation_z(roll),
            ),
        );
    }
    chest_arm_root
}

fn spawn_one(commands: &mut Commands, kit: &Kit, index: usize, spot: Vec2) {
    let palette = index % MONSTER_PALETTES.len();
    let (skin, crest) = MONSTER_PALETTES[palette];
    let yaw = spot.x.atan2(spot.y);
    let root_transform = Transform::from_xyz(spot.x, MONSTER_START_Y, spot.y)
        .with_rotation(Quat::from_rotation_y(yaw));
    let root = commands
        .spawn((
            root_transform,
            PrevPose::from_transform(root_transform),
            Visibility::Inherited,
            RigidBody::Dynamic,
            Collider::capsule_y(MONSTER_HALF_H, MONSTER_RADIUS),
            AdditionalMassProperties::Mass(MONSTER_MASS),
            LockedAxes::ROTATION_LOCKED_X | LockedAxes::ROTATION_LOCKED_Z,
            Velocity::zero(),
            ExternalImpulse::default(),
            Damping {
                linear_damping: 0.45,
                angular_damping: 1.4,
            },
            Friction::coefficient(0.82),
            Restitution::coefficient(0.22),
            CollisionGroups::new(GROUP_MONSTER, Group::ALL),
            ActiveEvents::COLLISION_EVENTS,
            Ccd::enabled(),
        ))
        .id();

    let visual = commands
        .spawn((
            VisualRoot { owner: root },
            Transform::default(),
            Visibility::Inherited,
            ChildOf(root),
        ))
        .id();

    let socket_core = spawn_body_and_head(commands, kit, visual, skin, crest);
    let left_leg = spawn_leg(commands, kit, visual, crest, -1.);
    let right_leg = spawn_leg(commands, kit, visual, crest, 1.);
    let chest_arm_root = spawn_chest_arm(commands, kit, visual, skin, crest);
    let arm_target = commands
        .spawn((
            ArmTarget { monster: root },
            Transform::from_translation(CHEST_SOCKET_LOCAL + Vec3::new(0., -0.02, -0.68)),
            Collider::ball(0.62),
            Sensor,
            CollisionGroups::new(GROUP_ARM_TARGET, Group::NONE),
            ChildOf(root),
        ))
        .id();

    let fi = f32::from(u16::try_from(index).unwrap_or(0));
    commands.entity(root).insert(Monster {
        state: MonsterState::Stalking,
        palette,
        speed: 3.1 + 0.85 * (fi * 3.71).sin(),
        yaw,
        phase: fi * 1.3,
        flank: if index.is_multiple_of(2) { 0.42 } else { -0.42 },
        has_arm: true,
        chest_arm_root,
        arm_target,
        socket_core,
        left_leg,
        right_leg,
        domino_cooldown: 0.,
    });
}

fn shortest_angle(from: f32, to: f32) -> f32 {
    let mut diff = (to - from) % std::f32::consts::TAU;
    if diff > std::f32::consts::PI {
        diff -= std::f32::consts::TAU;
    } else if diff < -std::f32::consts::PI {
        diff += std::f32::consts::TAU;
    }
    diff
}

fn step_monster_state(
    m: &mut Monster,
    pose: &mut Transform,
    vel: &mut Velocity,
    locked: &mut LockedAxes,
    impulse: &mut ExternalImpulse,
    session: &mut Session,
    player_pos: Vec3,
) -> bool {
    let to_player = (player_pos - pose.translation).with_y(0.);
    let dist = to_player.length();
    let dir = to_player.try_normalize().unwrap_or(Vec3::NEG_Z);
    let desired_yaw = (-dir.x).atan2(-dir.z);

    match m.state {
        MonsterState::Stalking => {
            let delta = shortest_angle(m.yaw, desired_yaw);
            m.yaw += delta.clamp(-5.8 * STEP, 5.8 * STEP);
            pose.rotation = Quat::from_rotation_y(m.yaw);
            vel.angular = Vec3::ZERO;

            let right = Vec3::new(-dir.z, 0., dir.x);
            let flank_weight = ((dist - 2.6) / 6.0).clamp(0., 0.55);
            let move_dir = (dir + right * (m.flank * flank_weight))
                .try_normalize()
                .unwrap_or(dir);
            let desired = if dist > 1.75 {
                move_dir * m.speed
            } else {
                Vec3::ZERO
            };
            vel.linear.x += (desired.x - vel.linear.x) * (10. * STEP).min(1.);
            vel.linear.z += (desired.z - vel.linear.z) * (10. * STEP).min(1.);
            m.phase += vel.linear.xz().length() * 2.4 * STEP;

            if m.has_arm && dist < 3.1 && delta.abs() < 0.72 {
                m.state = MonsterState::Windup { timer: 0.46 };
            }
        }
        MonsterState::Windup { ref mut timer } => {
            *timer -= STEP;
            let delta = shortest_angle(m.yaw, desired_yaw);
            m.yaw += delta.clamp(-3.5 * STEP, 3.5 * STEP);
            pose.rotation = Quat::from_rotation_y(m.yaw);
            vel.linear.x *= 0.86;
            vel.linear.z *= 0.86;
            vel.angular = Vec3::ZERO;
            if *timer <= 0. {
                let lunge = pose.rotation * Vec3::NEG_Z * 8.2;
                vel.linear.x = lunge.x;
                vel.linear.z = lunge.z;
                m.state = MonsterState::Swiping {
                    timer: 0.34,
                    hit_player: false,
                };
            }
        }
        MonsterState::Swiping {
            ref mut timer,
            ref mut hit_player,
        } => {
            *timer -= STEP;
            vel.linear.x *= 0.92;
            vel.linear.z *= 0.92;
            vel.angular = Vec3::ZERO;
            if !*hit_player && *timer < 0.24 && *timer > 0.08 && dist < 2.25 {
                let forward = pose.rotation * Vec3::NEG_Z;
                if forward.dot(dir) > 0.35 {
                    *hit_player = true;
                    session.player_knockback += dir * 9.5 + Vec3::Y * 1.4;
                    session.kick_camera(dir, 0.16, 1.5);
                }
            }
            if *timer <= 0. {
                m.state = MonsterState::Stalking;
            }
        }
        MonsterState::BeingRipped => {
            let delta = shortest_angle(m.yaw, desired_yaw);
            m.yaw += delta.clamp(-9. * STEP, 9. * STEP);
            pose.rotation = Quat::from_rotation_y(m.yaw);
            vel.linear.x *= 0.72;
            vel.linear.z *= 0.72;
            vel.angular = Vec3::ZERO;
            if dist > 2.1 {
                impulse.impulse += dir * (MONSTER_MASS * 2.5 * STEP);
            }
        }
        MonsterState::Launched { ref mut timer } => {
            *timer -= STEP;
            let settled = vel.linear.length() < 2.8 && pose.translation.y < MONSTER_START_Y + 0.6;
            if *timer <= 0. && (settled || *timer < -0.9) {
                *locked = LockedAxes::ROTATION_LOCKED_X | LockedAxes::ROTATION_LOCKED_Z;
                m.yaw = desired_yaw;
                pose.rotation = Quat::from_rotation_y(m.yaw);
                pose.translation.y = pose.translation.y.max(MONSTER_START_Y);
                vel.angular = Vec3::ZERO;
                m.state = MonsterState::Stalking;
            }
        }
        MonsterState::Dying { ref mut timer } => {
            *timer -= STEP;
            if *timer <= 0. {
                return true;
            }
        }
    }
    false
}

pub fn ai_step(
    mut commands: Commands,
    session: ResMut<Session>,
    player: Single<&Transform, (With<Player>, Without<Monster>)>,
    mut monsters: Query<(
        Entity,
        &mut Monster,
        &mut Transform,
        &mut Velocity,
        &mut LockedAxes,
        &mut ExternalImpulse,
    )>,
) {
    if !session.active {
        for (_, _, _, mut vel, _, _) in &mut monsters {
            vel.linear = Vec3::ZERO;
            vel.angular = Vec3::ZERO;
        }
        return;
    }
    let player_pos = player.into_inner().translation;
    let limit = EDGE - 1.2;
    let session = session.into_inner();

    for (entity, m, mut pose, mut vel, mut locked, mut impulse) in &mut monsters {
        let m = m.into_inner();
        m.domino_cooldown = (m.domino_cooldown - STEP).max(0.);
        if step_monster_state(
            m,
            &mut pose,
            &mut vel,
            &mut locked,
            &mut impulse,
            session,
            player_pos,
        ) {
            commands.spawn(Burst {
                at: pose.translation,
                normal: Vec3::Y,
                color: MONSTER_PALETTES[m.palette].0,
                count: 14,
                speed: 7.5,
            });
            commands.entity(entity).despawn();
            continue;
        }
        if pose.translation.x.abs() > limit {
            pose.translation.x = pose.translation.x.clamp(-limit, limit);
            vel.linear.x = -vel.linear.x * 0.4;
        }
        if pose.translation.z.abs() > limit {
            pose.translation.z = pose.translation.z.clamp(-limit, limit);
            vel.linear.z = -vel.linear.z * 0.4;
        }
    }
}

pub fn domino_collisions(
    mut commands: Commands,
    mut session: ResMut<Session>,
    sounds: Res<audio::Sounds>,
    mut events: MessageReader<CollisionEvent>,
    mut monsters: Query<(
        &mut Monster,
        &Transform,
        &Velocity,
        &mut LockedAxes,
        &mut ExternalImpulse,
    )>,
) {
    let mut hits: Vec<(Entity, Vec3, Vec3)> = Vec::new();
    for event in events.read() {
        let CollisionEvent::Started(a, b, _) = *event else {
            continue;
        };
        let Ok([(ma, ta, va, _, _), (mb, tb, vb, _, _)]) = monsters.get_many([a, b]) else {
            continue;
        };
        let a_flying = matches!(
            ma.state,
            MonsterState::Launched { .. } | MonsterState::Dying { .. }
        );
        let b_flying = matches!(
            mb.state,
            MonsterState::Launched { .. } | MonsterState::Dying { .. }
        );
        if a_flying
            && !b_flying
            && mb.domino_cooldown <= 0.
            && va.linear.length() >= DOMINO_MIN_SPEED
        {
            let dir = (tb.translation - ta.translation)
                .with_y(0.)
                .try_normalize()
                .unwrap_or(Vec3::NEG_Z);
            hits.push((b, dir * va.linear.length().min(18.), tb.translation));
        } else if b_flying
            && !a_flying
            && ma.domino_cooldown <= 0.
            && vb.linear.length() >= DOMINO_MIN_SPEED
        {
            let dir = (ta.translation - tb.translation)
                .with_y(0.)
                .try_normalize()
                .unwrap_or(Vec3::NEG_Z);
            hits.push((a, dir * vb.linear.length().min(18.), ta.translation));
        }
    }

    let sounds = sounds.into_inner();
    for (victim, carry_vel, at) in hits {
        if let Ok((mut m, _, _, mut locked, mut impulse)) = monsters.get_mut(victim) {
            if matches!(
                m.state,
                MonsterState::Dying { .. } | MonsterState::BeingRipped
            ) {
                continue;
            }
            let dir = carry_vel.with_y(0.).try_normalize().unwrap_or(Vec3::NEG_Z);
            let speed = carry_vel.length();
            *locked = LockedAxes::empty();
            m.state = MonsterState::Launched { timer: 0.85 };
            m.domino_cooldown = 0.45;
            impulse.impulse += (dir * (speed * 0.95 + 6.5) + Vec3::Y * 4.6) * MONSTER_MASS;
            let spin = Vec3::Y.cross(dir).try_normalize().unwrap_or(Vec3::X);
            impulse.torque_impulse += spin * (MONSTER_MASS * 6.5);
            commands.spawn(Burst {
                at: at + Vec3::Y * 0.4,
                normal: -dir,
                color: ORANGE,
                count: 8,
                speed: 6.5,
            });
            audio::play_varied(&mut commands, &sounds.domino, 0.94, 0.85);
            session.set_callout("DOMINO!", 0.55);
            session.kick_camera(-dir, 0.08, 0.8);
        }
    }
}

pub fn animate_monsters(
    session: Res<Session>,
    time: Res<Time>,
    monsters: Query<(Entity, &Monster)>,
    mut parts: Query<&mut Transform>,
) {
    let session = session.into_inner();
    let t = time.into_inner().elapsed_secs();
    let rip_progress = session.rip.as_ref().map(|r| (r.monster, r.progress));

    for (entity, m) in &monsters {
        let stride = if matches!(m.state, MonsterState::Stalking) {
            m.phase.sin()
        } else {
            0.
        };
        if let Ok(mut leg) = parts.get_mut(m.left_leg) {
            leg.rotation = Quat::from_rotation_x(0.45 * stride);
        }
        if let Ok(mut leg) = parts.get_mut(m.right_leg) {
            leg.rotation = Quat::from_rotation_x(-0.45 * stride);
        }

        if let Ok(mut arm) = parts.get_mut(m.chest_arm_root) {
            let targeted = session.targeted_monster == Some(entity) && m.can_be_ripped();
            let base_scale = if targeted {
                1.08 + 0.06 * (t * 14.).sin()
            } else {
                1.0
            };
            match m.state {
                MonsterState::Windup { timer } => {
                    let u = 1. - (timer / 0.46).clamp(0., 1.);
                    arm.translation = CHEST_SOCKET_LOCAL + Vec3::new(0., 0.16 * u, 0.12 * u);
                    arm.rotation = Quat::from_euler(EulerRot::YXZ, 0.45 * u, 0.55 * u, 0.);
                    arm.scale = Vec3::splat(base_scale * (1. + 0.08 * u));
                }
                MonsterState::Swiping { timer, .. } => {
                    let u = 1. - (timer / 0.34).clamp(0., 1.);
                    let sweep = (u * std::f32::consts::PI).sin();
                    arm.translation =
                        CHEST_SOCKET_LOCAL + Vec3::new(0., -0.06 * sweep, -0.42 * sweep);
                    arm.rotation =
                        Quat::from_euler(EulerRot::YXZ, -1.1 * (u - 0.5), -0.35 * sweep, 0.);
                    arm.scale = Vec3::splat(base_scale);
                }
                MonsterState::BeingRipped => {
                    let p = rip_progress
                        .filter(|(id, _)| *id == entity)
                        .map_or(0., |(_, prog)| prog);
                    let jitter = Vec3::new(
                        (t * 78.).sin() * 0.05 * p,
                        (t * 92.).cos() * 0.05 * p,
                        -0.48 * p,
                    );
                    arm.translation = CHEST_SOCKET_LOCAL + jitter;
                    arm.rotation = Quat::from_rotation_x(-0.18 * p);
                    arm.scale = Vec3::new(1. - 0.12 * p, 1. - 0.12 * p, 1. + 0.55 * p);
                }
                _ => {
                    let idle = (t * 3.1 + m.phase).sin();
                    arm.translation = CHEST_SOCKET_LOCAL + Vec3::new(0., 0.04 * idle, -0.04 * idle);
                    arm.rotation =
                        Quat::from_euler(EulerRot::YXZ, 0.12 * idle, 0.08 * idle.abs(), 0.);
                    arm.scale = Vec3::splat(base_scale);
                }
            }
        }

        if let Ok(mut core) = parts.get_mut(m.socket_core) {
            core.scale = if m.has_arm {
                Vec3::new(0.14, 0.14, 0.08)
            } else {
                let pulse = 1. + 0.25 * (t * 18.).sin();
                Vec3::new(0.22 * pulse, 0.22 * pulse, 0.14)
            };
        }
    }
}
