//! Reactive combat HUD: center rip/swing reticle, remaining aliens counter, and combo rank.
use super::{Session, scene::color};
use bevy::prelude::*;

#[derive(Component, Clone, Copy)]
pub enum Field {
    Progress,
    Guide,
    Feedback,
    Keys,
    ReticlePrompt,
    ComboCount,
    ComboRank,
}

#[derive(Component)]
pub struct ReticleDot;

impl Field {
    fn label(self, session: &Session) -> String {
        match self {
            Self::Progress => format!("ALIENS     /     {} LEFT", session.remaining),
            Self::Guide if session.remaining == 0 => {
                "ARENA CLEAR    /    Enter to reset".into()
            }
            Self::Guide if !session.active => "PAUSED    /    Click to resume".into(),
            Self::Keys if !session.active => {
                "LMB Rip or 3-Hit Slam   RMB Rip / Throw / Pickup   Shift Evade-Cancel   Space Jump   V View   Q Shoulder   Enter Reset"
                    .into()
            }
            Self::Feedback if session.active && session.callout_timer > 0. => {
                session.callout.into()
            }
            Self::ReticlePrompt if session.active && session.rip.is_some() => "RIPPING...".into(),
            Self::ReticlePrompt if session.active && session.targeted_monster.is_some() => {
                if session.held_arm.is_some() {
                    "[RMB] RIP ARM".into()
                } else {
                    "[LMB / RMB] RIP ARM".into()
                }
            }
            Self::ReticlePrompt if session.active && session.targeted_loose_arm.is_some() => {
                "[RMB] PICK UP ARM".into()
            }
            Self::ComboCount if session.active && session.hit_counter.hits >= 2 => {
                format!("{} HITS", session.hit_counter.hits)
            }
            Self::ComboRank if session.active && !session.hit_counter.rank().is_empty() => {
                session.hit_counter.rank().into()
            }
            _ => String::new(),
        }
    }
}

fn center(bottom: Val) -> Node {
    Node {
        position_type: PositionType::Absolute,
        bottom,
        left: percent(50),
        margin: UiRect::left(px(-440)),
        padding: UiRect::axes(px(20), px(12)),
        ..default()
    }
}

fn spawn_label(commands: &mut Commands, field: Field, size: f32, node: Node, bg: Color, fg: Color) {
    commands.spawn((
        field,
        Text::default(),
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(fg),
        TextLayout::justify(Justify::Center),
        BackgroundColor(bg),
        BorderColor::all(color(0xff_64_31)),
        node,
    ));
}

fn spawn_reticle(commands: &mut Commands) {
    commands.spawn((
        ReticleDot,
        Node {
            position_type: PositionType::Absolute,
            width: px(8),
            height: px(8),
            left: percent(50),
            top: percent(50),
            margin: UiRect {
                left: px(-4),
                top: px(-4),
                ..default()
            },
            ..default()
        },
        BackgroundColor(Color::srgba(1., 1., 1., 0.85)),
    ));
}

pub fn setup(mut commands: Commands) {
    let panel = Color::srgba(0.03, 0.065, 0.10, 0.90);
    let abs = PositionType::Absolute;
    spawn_label(
        &mut commands,
        Field::Progress,
        18.,
        Node {
            position_type: abs,
            top: px(22),
            left: px(22),
            padding: UiRect::axes(px(16), px(10)),
            border: UiRect::left(px(5)),
            ..default()
        },
        panel,
        Color::WHITE,
    );
    spawn_label(
        &mut commands,
        Field::Guide,
        20.,
        Node {
            width: px(880),
            border: UiRect::top(px(3)),
            ..center(px(64))
        },
        panel,
        Color::WHITE,
    );
    spawn_label(
        &mut commands,
        Field::Keys,
        12.,
        Node {
            width: px(880),
            ..center(px(22))
        },
        panel,
        color(0xc3_df_e6),
    );
    spawn_label(
        &mut commands,
        Field::Feedback,
        24.,
        Node {
            position_type: abs,
            width: px(240),
            left: percent(50),
            padding: UiRect::axes(px(10), px(6)),
            top: percent(15),
            margin: UiRect::left(px(-120)),
            ..default()
        },
        panel,
        color(0xff_d2_4a),
    );
    spawn_label(
        &mut commands,
        Field::ReticlePrompt,
        14.,
        Node {
            position_type: abs,
            width: px(240),
            left: percent(50),
            top: percent(54),
            margin: UiRect::left(px(-120)),
            padding: UiRect::axes(px(8), px(4)),
            ..default()
        },
        Color::srgba(0.03, 0.065, 0.10, 0.72),
        color(0xff_e5_49),
    );
    spawn_combo_hud(&mut commands, panel);
    spawn_reticle(&mut commands);
}

fn spawn_combo_hud(commands: &mut Commands, panel: Color) {
    let abs = PositionType::Absolute;
    spawn_label(
        commands,
        Field::ComboCount,
        28.,
        Node {
            position_type: abs,
            top: px(22),
            right: px(22),
            padding: UiRect::axes(px(18), px(8)),
            border: UiRect::right(px(5)),
            ..default()
        },
        panel,
        color(0xff_bc_38),
    );
    spawn_label(
        commands,
        Field::ComboRank,
        15.,
        Node {
            position_type: abs,
            top: px(72),
            right: px(22),
            padding: UiRect::axes(px(14), px(4)),
            ..default()
        },
        panel,
        color(0xff_64_31),
    );
}

type ReticleQuery<'w, 's> = Single<
    'w,
    's,
    (
        &'static mut Node,
        &'static mut BackgroundColor,
        &'static mut Visibility,
    ),
    (With<ReticleDot>, Without<Field>),
>;

/// What the HUD shows: its fields and the reticle.
type Shown = Or<(With<Field>, With<ReticleDot>)>;

/// Nothing of the fight over the title screen.
pub fn hide(mut shown: Query<&mut Visibility, Shown>) {
    for mut visibility in &mut shown {
        visibility.set_if_neq(Visibility::Hidden);
    }
}

pub fn update(
    session: Res<Session>,
    mut labels: Query<(&Field, &mut Text, &mut Visibility)>,
    mut reticle: ReticleQuery<'_, '_>,
) {
    let session = session.into_inner();
    for (field, mut text, mut visibility) in &mut labels {
        let value = field.label(session);
        visibility.set_if_neq(if value.is_empty() {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
        if text.0 != value {
            text.0 = value;
        }
    }
    let (ref mut node, ref mut bg, ref mut vis) = *reticle;
    vis.set_if_neq(if session.active {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    if session.rip.is_some() || session.targeted_monster.is_some() {
        node.width = px(14);
        node.height = px(14);
        node.margin.left = px(-7);
        node.margin.top = px(-7);
        bg.0 = color(0xff_64_31);
    } else if session.held_arm.is_some() {
        node.width = px(10);
        node.height = px(10);
        node.margin.left = px(-5);
        node.margin.top = px(-5);
        bg.0 = color(0x80_ff_ff);
    } else {
        node.width = px(8);
        node.height = px(8);
        node.margin.left = px(-4);
        node.margin.top = px(-4);
        bg.0 = Color::srgba(1., 1., 1., 0.85);
    }
}
