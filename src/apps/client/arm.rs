//! 2-segment Rapier physics alien chest-arm: immediate rip, PD wielded whipping, impacts, and throwing.
use crate::{
    Player, Session, audio,
    monster::{ArmTarget, CHEST_SOCKET_LOCAL, MONSTER_START_Y, Monster, MonsterState},
    scene::{
        Burst, Framing, GROUP_HELD_ARM, GROUP_LOOSE_ARM, GROUP_MONSTER, GROUP_WORLD, ICHOR, INK,
        Kit, MONSTER_PALETTES, ORANGE, PrevPose, STEEL, VisualRoot, YELLOW,
    },
};
use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use combat::{
    MONSTER_MASS, RIP_DURATION, RIP_REACH, STEP, SwingKind, impact_impulse, pd_track_velocity,
};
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
}

#[derive(Component)]
pub struct ArmSegment;

#[derive(Clone, Copy, Debug)]
pub struct RipState {
    pub monster: Entity,
    pub progress: f32,
}

fn spawn_upper_segment(
    commands: &mut Commands,
    kit: &Kit,
    origin: Vec3,
    rot: Quat,
    crest: u32,
) -> Entity {
    let held_groups = CollisionGroups::new(GROUP_HELD_ARM, GROUP_WORLD | GROUP_MONSTER);
    let upper_t = Transform::from_translation(origin).with_rotation(rot);
    let upper = commands
        .spawn((
            ArmSegment,
            upper_t,
            PrevPose::from_transform(upper_t),
            Visibility::Inherited,
            RigidBody::Dynamic,
            Collider::capsule_y(0.28, 0.13),
            AdditionalMassProperties::Mass(3.5),
            Velocity::zero(),
            GravityScale(0.),
            Damping {
                linear_damping: 0.55,
                angular_damping: 0.9,
            },
            Restitution::coefficient(0.25),
            held_groups,
            Ccd::enabled(),
        ))
        .id();

    let upper_vis = commands
        .spawn((
            VisualRoot { owner: upper },
            Transform::default(),
            Visibility::Inherited,
            ChildOf(upper),
        ))
        .id();
    commands.spawn((
        kit.part(
            &kit.cube,
            crest,
            Transform::from_scale(Vec3::new(0.25, 0.68, 0.25)),
        ),
        ChildOf(upper_vis),
    ));
    commands.spawn((
        kit.part(
            &kit.stone,
            ICHOR,
            Transform::from_xyz(0., -0.34, 0.).with_scale(Vec3::new(0.16, 0.12, 0.16)),
        ),
        ChildOf(upper_vis),
    ));
    commands.spawn((
        kit.part(
            &kit.stone,
            STEEL,
            Transform::from_xyz(0., 0.36, 0.).with_scale(Vec3::splat(0.18)),
        ),
        ChildOf(upper_vis),
    ));
    upper
}

fn spawn_forearm_segment(
    commands: &mut Commands,
    kit: &Kit,
    upper: Entity,
    origin: Vec3,
    rot: Quat,
    skin: u32,
) -> Entity {
    let held_groups = CollisionGroups::new(GROUP_HELD_ARM, GROUP_WORLD | GROUP_MONSTER);
    let forearm_t =
        Transform::from_translation(origin + rot * Vec3::new(0., 0.80, 0.)).with_rotation(rot);
    let joint = SphericalJointBuilder::new()
        .local_anchor1(Vec3::new(0., 0.36, 0.))
        .local_anchor2(Vec3::new(0., -0.44, 0.))
        .contacts_enabled(false)
        .limits(JointAxis::AngX, [-1.35, 1.35])
        .limits(JointAxis::AngY, [-0.65, 0.65])
        .limits(JointAxis::AngZ, [-1.35, 1.35])
        .motor_position(JointAxis::AngX, 0.24, 16., 2.5)
        .motor_position(JointAxis::AngY, 0., 12., 2.2)
        .motor_position(JointAxis::AngZ, 0., 16., 2.5)
        .build();

    let forearm = commands
        .spawn((
            (
                ArmSegment,
                forearm_t,
                PrevPose::from_transform(forearm_t),
                Visibility::Inherited,
                ArmForearm {
                    state: ArmState::Wielded,
                    hit_cooldowns: HashMap::new(),
                },
            ),
            (
                RigidBody::Dynamic,
                Collider::capsule_y(0.38, 0.18),
                AdditionalMassProperties::Mass(5.8),
                Velocity::zero(),
                GravityScale(0.35),
                Damping {
                    linear_damping: 0.28,
                    angular_damping: 0.38,
                },
                Restitution::coefficient(0.32),
                held_groups,
                ActiveEvents::COLLISION_EVENTS,
                Ccd::enabled(),
                ImpulseJoint::new(upper, joint),
            ),
        ))
        .id();

    let forearm_vis = commands
        .spawn((
            VisualRoot { owner: forearm },
            Transform::default(),
            Visibility::Inherited,
            ChildOf(forearm),
        ))
        .id();
    commands.spawn((
        kit.part(
            &kit.cube,
            skin,
            Transform::from_xyz(0., -0.02, 0.).with_scale(Vec3::new(0.31, 0.72, 0.29)),
        ),
        ChildOf(forearm_vis),
    ));
    commands.spawn((
        kit.part(
            &kit.cube,
            INK,
            Transform::from_xyz(0., 0.36, 0.).with_scale(Vec3::new(0.37, 0.26, 0.33)),
        ),
        ChildOf(forearm_vis),
    ));
    for (cx, cz, roll) in [(-0.14, -0.06, 0.22), (0., -0.10, 0.), (0.14, -0.06, -0.22)] {
        commands.spawn((
            kit.part(
                &kit.cube,
                YELLOW,
                Transform::from_xyz(cx, 0.58, cz)
                    .with_rotation(Quat::from_rotation_z(roll))
                    .with_scale(Vec3::new(0.09, 0.32, 0.10)),
            ),
            ChildOf(forearm_vis),
        ));
    }
    forearm
}

fn spawn_physics_arm(
    commands: &mut Commands,
    kit: &Kit,
    origin: Vec3,
    rot: Quat,
    palette: usize,
) -> (Entity, Entity) {
    let (skin, crest) = MONSTER_PALETTES[palette];
    let upper = spawn_upper_segment(commands, kit, origin, rot, crest);
    let forearm = spawn_forearm_segment(commands, kit, upper, origin, rot, skin);
    commands.entity(upper).insert(ArmUpper {
        forearm,
        state: ArmState::Wielded,
    });
    (upper, forearm)
}

type UpperMutQuery<'w, 's> = Query<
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

type ForearmMutQuery<'w, 's> = Query<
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

fn release_arm_to_world(
    uppers: &mut UpperMutQuery<'_, '_>,
    forearms: &mut ForearmMutQuery<'_, '_>,
    pair: (Entity, Entity),
    state: ArmState,
    launch_vel: Vec3,
    launch_ang: Vec3,
) {
    let loose_groups = CollisionGroups::new(
        GROUP_LOOSE_ARM,
        GROUP_WORLD | GROUP_MONSTER | GROUP_LOOSE_ARM,
    );
    if let Ok((mut u, mut g, mut cg, mut v)) = uppers.get_mut(pair.0) {
        u.state = state;
        g.0 = 1.0;
        *cg = loose_groups;
        v.linear = launch_vel;
        v.angular = launch_ang;
    }
    if let Ok((mut f, mut g, mut cg, mut v)) = forearms.get_mut(pair.1) {
        f.state = state;
        g.0 = 1.0;
        *cg = loose_groups;
        v.linear = launch_vel * 1.08;
        v.angular = launch_ang * 1.2;
    }
}

pub fn update_targets(
    mut session: ResMut<Session>,
    framing: Res<Framing>,
    player: Single<&Transform, With<Player>>,
    monsters: Query<(Entity, &Monster, &Transform)>,
    loose_arms: Query<(Entity, &ArmUpper, &Transform)>,
) {
    let framing = framing.into_inner();
    let player_pos = player.into_inner().translation;
    let aim_origin = framing.eye;
    let aim_dir = framing.aim_dir.try_normalize().unwrap_or(Vec3::NEG_Z);

    let mut best_monster = None;
    let mut best_score = f32::MAX;
    for (entity, m, pose) in &monsters {
        if !m.can_be_ripped() {
            continue;
        }
        let chest =
            pose.translation + pose.rotation * (CHEST_SOCKET_LOCAL + Vec3::new(0., 0., -0.55));
        let dist = player_pos.distance(chest);
        if dist > RIP_REACH {
            continue;
        }
        let to_chest = (chest - aim_origin).try_normalize().unwrap_or(aim_dir);
        let align = aim_dir.dot(to_chest);
        if align < 0.52 {
            continue;
        }
        let score = dist - align * 2.2;
        if score < best_score {
            best_score = score;
            best_monster = Some(entity);
        }
    }
    session.targeted_monster = best_monster;

    let mut best_loose = None;
    let mut best_loose_score = f32::MAX;
    if session.held_arm.is_none() && best_monster.is_none() {
        for (entity, upper, pose) in &loose_arms {
            if !matches!(upper.state, ArmState::Loose | ArmState::Thrown { .. }) {
                continue;
            }
            let dist = player_pos.distance(pose.translation);
            if dist > 3.6 {
                continue;
            }
            let to_arm = (pose.translation - aim_origin)
                .try_normalize()
                .unwrap_or(aim_dir);
            let align = aim_dir.dot(to_arm);
            if align < 0.62 {
                continue;
            }
            let score = dist - align * 2.0;
            if score < best_loose_score {
                best_loose_score = score;
                best_loose = Some(entity);
            }
        }
    }
    session.targeted_loose_arm = best_loose;
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct CombatWorld<'w, 's> {
    player: Single<'w, 's, &'static Transform, (With<Player>, Without<Monster>)>,
    monsters: Query<
        'w,
        's,
        (
            &'static mut Monster,
            &'static Transform,
            &'static mut LockedAxes,
            &'static mut ExternalImpulse,
        ),
    >,
    uppers: UpperMutQuery<'w, 's>,
    forearms: ForearmMutQuery<'w, 's>,
    vis: Query<'w, 's, &'static mut Visibility>,
}

fn advance_rip(
    commands: &mut Commands,
    session: &mut Session,
    kit: &Kit,
    sounds: &audio::Sounds,
    world: &mut CombatWorld<'_, '_>,
    player_pos: Vec3,
    aim_dir: Vec3,
) -> bool {
    let Some(mut rip) = session.rip else {
        return false;
    };
    rip.progress += STEP / RIP_DURATION;
    if rip.progress < 1.0 {
        session.rip = Some(rip);
        session.swing_pose = combat::SwingPose::guard();
        return true;
    }
    session.rip = None;
    if let Ok((mut m, pose, mut locked, mut impulse)) = world.monsters.get_mut(rip.monster) {
        let socket_world = pose.translation + pose.rotation * CHEST_SOCKET_LOCAL;
        let away = (pose.translation - player_pos)
            .with_y(0.)
            .try_normalize()
            .unwrap_or(aim_dir);

        // Ripping the center chest-arm kills the monster immediately!
        m.has_arm = false;
        m.state = MonsterState::Dying { timer: 2.4 };
        *locked = LockedAxes::empty();
        let spin = Vec3::Y.cross(away).try_normalize().unwrap_or(Vec3::X);
        impulse.impulse += (away * 15.5 + Vec3::Y * 6.8) * MONSTER_MASS;
        impulse.torque_impulse += (spin * 9.5 + Vec3::Y * 4.0) * MONSTER_MASS;
        session.remaining = session.remaining.saturating_sub(1);

        if let Ok(mut vis) = world.vis.get_mut(m.chest_arm_root) {
            *vis = Visibility::Hidden;
        }
        commands.entity(m.arm_target).despawn();
        commands.spawn(Burst {
            at: socket_world,
            normal: -away,
            color: ICHOR,
            count: 18,
            speed: 9.2,
        });
        let spawn_rot = Quat::from_rotation_arc(Vec3::Y, (-away + Vec3::Y * 0.4).normalize());
        let pair = spawn_physics_arm(commands, kit, socket_world, spawn_rot, m.palette);
        session.held_arm = Some(pair);
        session.prev_grip_target = Some(socket_world);
        session.trigger_hitstop(0.062);
        session.kick_camera(-away, 0.24, 5.0);
        session.set_callout("RIPPED!", 0.65);
        audio::play_varied(commands, &sounds.rip, 1.0, 1.0);
    }
    true
}

fn try_start_rip(
    commands: &mut Commands,
    session: &mut Session,
    sounds: &audio::Sounds,
    world: &mut CombatWorld<'_, '_>,
    player_pos: Vec3,
    aim_dir: Vec3,
) -> bool {
    let Some(target_entity) = session.targeted_monster else {
        return false;
    };
    let Ok((mut m, pose, _, _)) = world.monsters.get_mut(target_entity) else {
        return false;
    };
    if !m.can_be_ripped() {
        return false;
    }
    if let Some(old_pair) = session.held_arm.take() {
        let toss = session.facing() * Vec3::new(-4.5, 2.5, -2.5);
        release_arm_to_world(
            &mut world.uppers,
            &mut world.forearms,
            old_pair,
            ArmState::Loose,
            toss,
            Vec3::new(3., 5., -4.),
        );
    }
    session.combo.cancel();
    m.state = MonsterState::BeingRipped;
    session.rip = Some(RipState {
        monster: target_entity,
        progress: 0.,
    });
    let to_m = (pose.translation - player_pos)
        .with_y(0.)
        .try_normalize()
        .unwrap_or(aim_dir);
    if pose.translation.distance(player_pos) > 2.2 {
        session.lunge_vel += to_m * 7.5;
    }
    audio::play_varied(commands, &sounds.grab, 1.0, 0.9);
    true
}

fn handle_throw_or_pickup(
    commands: &mut Commands,
    session: &mut Session,
    framing: &Framing,
    sounds: &audio::Sounds,
    world: &mut CombatWorld<'_, '_>,
    aim_dir: Vec3,
) -> bool {
    if let Some(pair) = session.held_arm.take() {
        session.combo.cancel();
        let throw_dir = (framing.aim_point - (framing.eye + aim_dir * 0.6))
            .try_normalize()
            .unwrap_or(aim_dir);
        let throw_vel = throw_dir * 25. + Vec3::Y * 4.2 + session.speed * 0.35;
        let spin_axis = Vec3::Y.cross(throw_dir).try_normalize().unwrap_or(Vec3::X);
        release_arm_to_world(
            &mut world.uppers,
            &mut world.forearms,
            pair,
            ArmState::Thrown { grace: 0.85 },
            throw_vel,
            spin_axis * 17. + Vec3::Y * 5.,
        );
        session.kick_camera(-throw_dir, 0.14, 2.5);
        audio::play_varied(commands, &sounds.throw, 1.0, 0.95);
        return true;
    }
    if let Some(upper_id) = session.targeted_loose_arm
        && let Ok((mut u, mut ug, mut ucg, _)) = world.uppers.get_mut(upper_id)
    {
        let forearm_id = u.forearm;
        let held_groups = CollisionGroups::new(GROUP_HELD_ARM, GROUP_WORLD | GROUP_MONSTER);
        u.state = ArmState::Wielded;
        ug.0 = 0.;
        *ucg = held_groups;
        if let Ok((mut f, mut fg, mut fcg, _)) = world.forearms.get_mut(forearm_id) {
            f.state = ArmState::Wielded;
            fg.0 = 0.35;
            *fcg = held_groups;
        }
        session.held_arm = Some((upper_id, forearm_id));
        session.prev_grip_target = None;
        audio::play_varied(commands, &sounds.grab, 1.05, 0.85);
        return true;
    }
    false
}

pub fn combat_step(
    mut commands: Commands,
    session: ResMut<Session>,
    framing: Res<Framing>,
    kit: Res<Kit>,
    sounds: Res<audio::Sounds>,
    mut world: CombatWorld<'_, '_>,
) {
    if !session.active {
        return;
    }
    let framing = framing.into_inner();
    let player_pos = world.player.translation;
    let aim_dir = framing.aim_dir.try_normalize().unwrap_or(Vec3::NEG_Z);
    let sounds = sounds.into_inner();
    let kit = kit.into_inner();
    let session = session.into_inner();

    let lmb_pressed = session.actions.take_lmb();
    let rmb_pressed = session.actions.take_rmb();
    let lmb_held = session.actions.lmb_held();

    if advance_rip(
        &mut commands,
        session,
        kit,
        sounds,
        &mut world,
        player_pos,
        aim_dir,
    ) {
        return;
    }

    let wants_rip = (rmb_pressed && session.targeted_monster.is_some())
        || (lmb_pressed && session.held_arm.is_none() && session.targeted_monster.is_some());
    if wants_rip
        && try_start_rip(
            &mut commands,
            session,
            sounds,
            &mut world,
            player_pos,
            aim_dir,
        )
    {
        return;
    }

    if rmb_pressed
        && handle_throw_or_pickup(&mut commands, session, framing, sounds, &mut world, aim_dir)
    {
        return;
    }

    let has_arm = session.held_arm.is_some();
    let tick = session.combo.step(STEP, has_arm, lmb_pressed, lmb_held);
    session.swing_pose = tick.pose;
    if let Some(kind) = tick.started {
        let forward = session.facing() * Vec3::NEG_Z;
        session.lunge_vel += forward
            * if kind == SwingKind::Overhead {
                5.2
            } else {
                4.2
            };
        match kind {
            SwingKind::Shove => {
                audio::play_varied(&mut commands, &sounds.dash, 1.15, 0.7);
                for (mut m, pose, _, mut impulse) in &mut world.monsters {
                    if !m.is_live() {
                        continue;
                    }
                    let diff = (pose.translation - player_pos).with_y(0.);
                    let dir = diff.try_normalize().unwrap_or(forward);
                    if diff.length() < 2.6 && dir.dot(forward) > 0.45 {
                        impulse.impulse += (dir * 8.5 + Vec3::Y * 1.5) * MONSTER_MASS;
                        if matches!(m.state, MonsterState::Windup { .. }) {
                            m.state = MonsterState::Stalking;
                        }
                    }
                }
            }
            SwingKind::Forehand | SwingKind::Backhand | SwingKind::Overhead => {
                let pitch = if kind == SwingKind::Overhead {
                    0.82
                } else {
                    1.0
                };
                audio::play_varied(&mut commands, &sounds.whoosh, pitch, 0.92);
            }
        }
    }
}

pub fn drive_wielded_arm(
    mut session: ResMut<Session>,
    framing: Res<Framing>,
    player: Single<&Transform, (With<Player>, Without<ArmSegment>)>,
    mut uppers: Query<(&ArmUpper, &Transform, &mut Velocity), Without<ArmForearm>>,
    mut forearms: Query<(&mut ArmForearm, &mut Velocity), Without<ArmUpper>>,
) {
    let framing = framing.into_inner();
    for (mut forearm, _) in &mut forearms {
        for cd in forearm.hit_cooldowns.values_mut() {
            *cd = (*cd - STEP).max(0.);
        }
        forearm.hit_cooldowns.retain(|_, cd| *cd > 0.);
        if let ArmState::Thrown { ref mut grace } = forearm.state {
            *grace -= STEP;
            if *grace <= 0. {
                forearm.state = ArmState::Loose;
            }
        }
    }

    let Some((upper_id, forearm_id)) = session.held_arm else {
        session.prev_grip_target = None;
        return;
    };
    let Ok((_, upper_pose, mut upper_vel)) = uppers.get_mut(upper_id) else {
        session.held_arm = None;
        return;
    };

    let player_pos = player.into_inner().translation;
    let aim_quat = if framing.inside {
        framing.camera_rot
    } else {
        let shoulder = player_pos + Vec3::Y * 0.42;
        let to_aim = (framing.aim_point - shoulder)
            .try_normalize()
            .unwrap_or(session.facing() * Vec3::NEG_Z);
        Transform::from_translation(shoulder)
            .looking_to(to_aim, Vec3::Y)
            .rotation
    };

    let anchor = if framing.inside {
        framing.eye + aim_quat * Vec3::new(0.0, -0.20, -0.10)
    } else {
        player_pos + Vec3::Y * 0.42
    };

    let pose = session.swing_pose;
    let target_pos = anchor + aim_quat * pose.grip_offset;
    let target_rot = aim_quat * pose.grip_rotation;
    let target_vel = session.prev_grip_target.map_or(Vec3::ZERO, |prev| {
        ((target_pos - prev) / STEP).clamp_length_max(28.)
    });
    session.prev_grip_target = Some(target_pos);

    let (linvel, angvel) = pd_track_velocity(
        upper_pose.translation,
        upper_pose.rotation,
        target_pos,
        target_rot,
        target_vel,
    );
    upper_vel.linear = linvel;
    upper_vel.angular = angvel;

    if pose.active
        && let Ok((_, mut fvel)) = forearms.get_mut(forearm_id)
    {
        let whip = target_vel * 0.32;
        fvel.linear = (fvel.linear + whip * (8. * STEP)).clamp_length_max(42.);
    }
}

pub fn resolve_arm_impacts(
    mut commands: Commands,
    mut session: ResMut<Session>,
    sounds: Res<audio::Sounds>,
    mut events: MessageReader<CollisionEvent>,
    mut forearms: Query<(&mut ArmForearm, &Transform, &Velocity)>,
    uppers: Query<(&ArmUpper, &Transform, &Velocity), Without<ArmForearm>>,
    mut monsters: Query<(
        &mut Monster,
        &Transform,
        &mut LockedAxes,
        &mut ExternalImpulse,
    )>,
) {
    let sounds = sounds.into_inner();
    let active_swing = session.swing_pose.active;

    for event in events.read() {
        let CollisionEvent::Started(e1, e2, _) = *event else {
            continue;
        };
        let (arm_entity, monster_entity) = if monsters.contains(e1) {
            (e2, e1)
        } else if monsters.contains(e2) {
            (e1, e2)
        } else {
            continue;
        };

        let (tip_vel, is_thrown, arm_pos, forearm_id) =
            if let Ok((forearm, f_pose, f_vel)) = forearms.get(arm_entity) {
                if matches!(forearm.state, ArmState::Wielded)
                    && !active_swing
                    && f_vel.linear.length() < 9.5
                {
                    continue;
                }
                if forearm.hit_cooldowns.contains_key(&monster_entity) {
                    continue;
                }
                let tip_r = f_pose.rotation * Vec3::new(0., 0.50, 0.);
                let tip_v = f_vel.linear + f_vel.angular.cross(tip_r);
                (
                    tip_v,
                    matches!(forearm.state, ArmState::Thrown { .. }),
                    f_pose.translation + tip_r,
                    Some(arm_entity),
                )
            } else if let Ok((upper, u_pose, u_vel)) = uppers.get(arm_entity) {
                if !matches!(upper.state, ArmState::Thrown { .. }) {
                    continue;
                }
                if let Ok((f, _, _)) = forearms.get(upper.forearm)
                    && f.hit_cooldowns.contains_key(&monster_entity)
                {
                    continue;
                }
                (u_vel.linear, true, u_pose.translation, Some(upper.forearm))
            } else {
                continue;
            };

        let Ok((mut m, m_pose, mut locked, mut impulse)) = monsters.get_mut(monster_entity) else {
            continue;
        };
        if matches!(m.state, MonsterState::BeingRipped) {
            continue;
        }
        let fallback_dir = (m_pose.translation - arm_pos)
            .with_y(0.)
            .try_normalize()
            .unwrap_or(Vec3::NEG_Z);
        let Some(hit) = impact_impulse(tip_vel, fallback_dir, is_thrown) else {
            continue;
        };

        if let Some(fid) = forearm_id
            && let Ok((mut f, _, _)) = forearms.get_mut(fid)
        {
            f.hit_cooldowns.insert(monster_entity, 0.24);
        }

        *locked = LockedAxes::empty();
        impulse.impulse += hit.impulse;
        impulse.torque_impulse += hit.torque;
        if !matches!(m.state, MonsterState::Dying { .. }) {
            m.state = MonsterState::Launched { timer: 0.95 };
            m.domino_cooldown = 0.20;
        }

        let normal = (-fallback_dir + Vec3::Y * 0.25).normalize();
        let impact_at = m_pose
            .translation
            .lerp(arm_pos, 0.45)
            .with_y((m_pose.translation.y + 0.2).max(MONSTER_START_Y * 0.6));
        commands.spawn(Burst {
            at: impact_at,
            normal,
            color: ORANGE,
            count: 14,
            speed: 7.5 + hit.strength * 3.0,
        });
        session.trigger_hitstop(hit.hitstop);
        session.kick_camera(-fallback_dir, hit.shake, 2.2 * hit.strength);
        session.set_callout(if is_thrown { "BULLSEYE!" } else { "SMASH!" }, 0.45);
        let volume = (0.65 + 0.35 * hit.strength).clamp(0.65, 1.15);
        audio::play_varied(
            &mut commands,
            &sounds.hit,
            1.05 - 0.14 * hit.strength,
            volume,
        );
    }
}

pub fn cleanup_arm_targets(
    mut commands: Commands,
    targets: Query<(Entity, &ArmTarget)>,
    monsters: Query<(), With<Monster>>,
) {
    for (id, t) in &targets {
        if !monsters.contains(t.monster) {
            commands.entity(id).despawn();
        }
    }
}
