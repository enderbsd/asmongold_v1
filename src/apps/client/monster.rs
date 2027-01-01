//! Towering articulated alien brutes (~2.52 m tall) with one special center-chest arm each.
use crate::{
    Player, Session, audio,
    scene::{
        Burst, EYE_GOLD, GROUP_ARM_TARGET, GROUP_MONSTER, ICHOR, INK, Kit, MONSTER_PALETTES,
        OFFWHITE, ORANGE, PrevPose, SOCKET_DARK, STEEL, VisualRoot, YELLOW,
    },
};
use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use combat::{
    DOMINO_MIN_SPEED, EDGE, MONSTER_COUNT, MONSTER_MASS, RipPhase, STEP, rip_phase, spawn_positions,
};

pub const MONSTER_HALF_H: f32 = 0.74;
pub const MONSTER_RADIUS: f32 = 0.52;
pub const MONSTER_START_Y: f32 = MONSTER_HALF_H + MONSTER_RADIUS + 0.02;
pub const CHEST_SOCKET_LOCAL: Vec3 = Vec3::new(0., 0.26, -0.50);

const WINDUP_TIME: f32 = 0.68;
const SWIPE_TIME: f32 = 0.42;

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
                [side * 0.70, 0.54, 0.04],
                [0.27, 0.31, 0.33],
                -side * 0.3,
            ),
            (
                &kit.cube,
                OFFWHITE,
                [side * 0.40, 1.50, -0.02],
                [0.16, 0.44, 0.16],
                -side * 0.42,
            ),
            (
                &kit.cube,
                INK,
                [side * 0.24, 1.12, -0.52],
                [0.33, 0.20, 0.06],
                side * 0.26,
            ),
            (
                &kit.cube,
                EYE_GOLD,
                [side * 0.23, 1.10, -0.555],
                [0.18, 0.10, 0.03],
                side * 0.26,
            ),
            (
                &kit.cube,
                OFFWHITE,
                [side * 0.20, 0.86, -0.55],
                [0.09, 0.16, 0.04],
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
            [0., 0.16, 0.04],
            [1.18, 1.06, 0.88],
            Quat::IDENTITY,
        ),
        (
            &kit.cube,
            crest,
            [0., 0.62, 0.15],
            [1.36, 0.40, 0.78],
            Quat::IDENTITY,
        ),
        (
            &kit.cube,
            INK,
            [0., -0.38, 0.02],
            [0.92, 0.30, 0.70],
            Quat::IDENTITY,
        ),
        (
            &kit.cube,
            skin,
            [0., 1.02, -0.11],
            [0.92, 0.64, 0.78],
            Quat::IDENTITY,
        ),
        (
            &kit.cube,
            crest,
            [0., 1.35, 0.02],
            [0.70, 0.18, 0.70],
            Quat::IDENTITY,
        ),
        (
            &kit.cube,
            INK,
            [0., 0.84, -0.51],
            [0.58, 0.18, 0.06],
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
            [0.27, 0.16, 0.27],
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
            (CHEST_SOCKET_LOCAL + Vec3::new(0., 0., -0.05)).into(),
            [0.17, 0.17, 0.10],
            Quat::IDENTITY,
        ),
    )
}

fn spawn_leg(commands: &mut Commands, kit: &Kit, parent: Entity, crest: u32, side: f32) -> Entity {
    let hip = commands
        .spawn((
            Transform::from_xyz(side * 0.33, -0.46, 0.),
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
        part_pose([0., -0.28, 0.], [0.31, 0.56, 0.40], Quat::IDENTITY),
    );
    spawn_piece(
        commands,
        kit,
        hip,
        &kit.cube,
        INK,
        part_pose([0., -0.63, -0.07], [0.33, 0.24, 0.50], Quat::IDENTITY),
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
        (&kit.cube, crest, [0., -0.04, -0.38], [0.29, 0.29, 0.74]),
        (&kit.cube, ICHOR, [0., 0.0, -0.31], [0.33, 0.11, 0.20]),
        (&kit.stone, STEEL, [0., -0.06, -0.74], [0.21, 0.21, 0.21]),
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
            Transform::from_xyz(0., -0.06, -0.74).with_rotation(Quat::from_rotation_x(0.32)),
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
        part_pose([0., 0.02, -0.42], [0.35, 0.33, 0.78], Quat::IDENTITY),
    );
    spawn_piece(
        commands,
        kit,
        forearm_vis,
        &kit.cube,
        INK,
        part_pose([0., 0.04, -0.80], [0.42, 0.37, 0.29], Quat::IDENTITY),
    );
    for (cx, cy, roll) in [(-0.15, 0.09, 0.25), (0.0, 0.13, 0.), (0.15, 0.09, -0.25)] {
        spawn_piece(
            commands,
            kit,
            forearm_vis,
            &kit.cube,
            YELLOW,
            part_pose(
                [cx, cy, -1.04],
                [0.10, 0.12, 0.36],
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
                linear_damping: 0.42,
                angular_damping: 1.35,
            },
            Friction::coefficient(0.82),
            Restitution::coefficient(0.24),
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
            Transform::from_translation(CHEST_SOCKET_LOCAL + Vec3::new(0., -0.02, -0.74)),
            Collider::ball(0.70),
            Sensor,
            CollisionGroups::new(GROUP_ARM_TARGET, Group::NONE),
            ChildOf(root),
        ))
        .id();

    let fi = f32::from(u16::try_from(index).unwrap_or(0));
    commands.entity(root).insert(Monster {
        state: MonsterState::Stalking,
        palette,
        speed: 2.55 + 0.35 * (fi * 3.71).sin(),
        yaw,
        phase: fi * 1.3,
        flank: if index.is_multiple_of(2) { 0.48 } else { -0.48 },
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

fn step_stalking(
    m: &mut Monster,
    pose: &mut Transform,
    vel: &mut Velocity,
    dir: Vec3,
    dist: f32,
    desired_yaw: f32,
) {
    let delta = shortest_angle(m.yaw, desired_yaw);
    m.yaw += delta.clamp(-3.8 * STEP, 3.8 * STEP);
    pose.rotation = Quat::from_rotation_y(m.yaw);
    vel.angular = Vec3::ZERO;

    let right = Vec3::new(-dir.z, 0., dir.x);
    let flank_weight = ((dist - 2.8) / 6.5).clamp(0., 0.62);
    let move_dir = (dir + right * (m.flank * flank_weight))
        .try_normalize()
        .unwrap_or(dir);
    let desired = if dist > 2.0 {
        move_dir * m.speed
    } else {
        Vec3::ZERO
    };
    vel.linear.x += (desired.x - vel.linear.x) * (8.5 * STEP).min(1.);
    vel.linear.z += (desired.z - vel.linear.z) * (8.5 * STEP).min(1.);
    m.phase += vel.linear.xz().length() * 2.1 * STEP;

    if m.has_arm && dist < 3.4 && delta.abs() < 0.72 {
        m.state = MonsterState::Windup { timer: WINDUP_TIME };
    }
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
        MonsterState::Stalking => step_stalking(m, pose, vel, dir, dist, desired_yaw),
        MonsterState::Windup { ref mut timer } => {
            *timer -= STEP;
            let delta = shortest_angle(m.yaw, desired_yaw);
            m.yaw += delta.clamp(-2.8 * STEP, 2.8 * STEP);
            pose.rotation = Quat::from_rotation_y(m.yaw);
            vel.linear.x *= 0.86;
            vel.linear.z *= 0.86;
            vel.angular = Vec3::ZERO;
            if *timer <= 0. {
                let lunge = pose.rotation * Vec3::NEG_Z * 7.8;
                vel.linear.x = lunge.x;
                vel.linear.z = lunge.z;
                m.state = MonsterState::Swiping {
                    timer: SWIPE_TIME,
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
            if !*hit_player
                && !session.is_invulnerable()
                && *timer < 0.30
                && *timer > 0.10
                && dist < 2.45
            {
                let forward = pose.rotation * Vec3::NEG_Z;
                if forward.dot(dir) > 0.35 {
                    *hit_player = true;
                    session.player_knockback += dir * 10.5 + Vec3::Y * 1.6;
                    session.kick_camera(dir, 0.20, 2.0);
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
            vel.linear.x *= 0.68;
            vel.linear.z *= 0.68;
            vel.angular = Vec3::ZERO;
            if dist > 2.15 {
                impulse.impulse += dir * (MONSTER_MASS * 3.0 * STEP);
            }
        }
        MonsterState::Launched { ref mut timer } => {
            *timer -= STEP;
            let settled = vel.linear.length() < 2.6 && pose.translation.y < MONSTER_START_Y + 0.65;
            if *timer <= 0. && (settled || *timer < -1.1) {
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
    let limit = EDGE - 1.3;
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
                count: 16,
                speed: 8.0,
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
            hits.push((b, dir * va.linear.length().min(20.), tb.translation));
        } else if b_flying
            && !a_flying
            && ma.domino_cooldown <= 0.
            && vb.linear.length() >= DOMINO_MIN_SPEED
        {
            let dir = (ta.translation - tb.translation)
                .with_y(0.)
                .try_normalize()
                .unwrap_or(Vec3::NEG_Z);
            hits.push((a, dir * vb.linear.length().min(20.), ta.translation));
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
            m.state = MonsterState::Launched { timer: 1.05 };
            m.domino_cooldown = 0.45;
            impulse.impulse += (dir * (speed * 0.95 + 7.5) + Vec3::Y * 5.2) * MONSTER_MASS;
            let spin = Vec3::Y.cross(dir).try_normalize().unwrap_or(Vec3::X);
            impulse.torque_impulse += spin * (MONSTER_MASS * 7.2);
            commands.spawn(Burst {
                at: at + Vec3::Y * 0.45,
                normal: -dir,
                color: ORANGE,
                count: 10,
                speed: 7.2,
            });
            audio::play_varied(&mut commands, &sounds.domino, 0.92, 0.92);
            session.hit_counter.register(1);
            session.set_callout("DOMINO!", 0.60);
            session.kick_camera(-dir, 0.10, 1.0);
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
            leg.rotation = Quat::from_rotation_x(0.42 * stride);
        }
        if let Ok(mut leg) = parts.get_mut(m.right_leg) {
            leg.rotation = Quat::from_rotation_x(-0.42 * stride);
        }

        if let Ok(mut arm) = parts.get_mut(m.chest_arm_root) {
            let targeted = session.targeted_monster == Some(entity) && m.can_be_ripped();
            let base_scale = if targeted {
                1.10 + 0.07 * (t * 13.).sin()
            } else {
                1.0
            };
            match m.state {
                MonsterState::Windup { timer } => {
                    let u = 1. - (timer / WINDUP_TIME).clamp(0., 1.);
                    arm.translation = CHEST_SOCKET_LOCAL + Vec3::new(0., 0.24 * u, 0.16 * u);
                    arm.rotation = Quat::from_euler(EulerRot::YXZ, 0.58 * u, 0.72 * u, 0.);
                    arm.scale = Vec3::splat(base_scale * (1. + 0.14 * u));
                }
                MonsterState::Swiping { timer, .. } => {
                    let u = 1. - (timer / SWIPE_TIME).clamp(0., 1.);
                    let sweep = (u * std::f32::consts::PI).sin();
                    arm.translation =
                        CHEST_SOCKET_LOCAL + Vec3::new(0., -0.08 * sweep, -0.50 * sweep);
                    arm.rotation =
                        Quat::from_euler(EulerRot::YXZ, -1.25 * (u - 0.5), -0.40 * sweep, 0.);
                    arm.scale = Vec3::splat(base_scale);
                }
                MonsterState::BeingRipped => {
                    let p = rip_progress
                        .filter(|(id, _)| *id == entity)
                        .map_or(0., |(_, prog)| prog);
                    let (phase, u) = rip_phase(p);
                    let stretch = match phase {
                        RipPhase::Clamp => 0.12 * u,
                        RipPhase::Tug => 0.12 + 0.65 * u,
                        RipPhase::Snap => 0.77 + 0.25 * u,
                    };
                    let amp = if phase == RipPhase::Clamp {
                        0.02
                    } else {
                        0.065 * stretch
                    };
                    let jitter = Vec3::new(
                        (t * 82.).sin() * amp,
                        (t * 96.).cos() * amp,
                        -0.62 * stretch,
                    );
                    arm.translation = CHEST_SOCKET_LOCAL + jitter;
                    arm.rotation = Quat::from_rotation_x(-0.22 * stretch);
                    arm.scale = Vec3::new(
                        1. - 0.16 * stretch,
                        1. - 0.16 * stretch,
                        1. + 0.72 * stretch,
                    );
                }
                _ => {
                    let idle = (t * 2.6 + m.phase).sin();
                    arm.translation = CHEST_SOCKET_LOCAL + Vec3::new(0., 0.05 * idle, -0.04 * idle);
                    arm.rotation =
                        Quat::from_euler(EulerRot::YXZ, 0.14 * idle, 0.09 * idle.abs(), 0.);
                    arm.scale = Vec3::splat(base_scale);
                }
            }
        }

        if let Ok(mut core) = parts.get_mut(m.socket_core) {
            core.scale = if m.has_arm {
                Vec3::new(0.16, 0.16, 0.09)
            } else {
                let pulse = 1. + 0.28 * (t * 16.).sin();
                Vec3::new(0.26 * pulse, 0.26 * pulse, 0.16)
            };
        }
    }
}
