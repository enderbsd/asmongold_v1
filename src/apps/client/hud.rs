//! Reactive combat HUD: center rip/swing reticle, remaining aliens counter, callouts, and guide.
use super::{Session, scene::color};
use bevy::prelude::*;
use combat::MONSTER_COUNT;

#[derive(Component, Clone, Copy)]
pub enum Field {
    Progress,
    Guide,
    Feedback,
    Keys,
    ReticlePrompt,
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
            Self::Guide if !session.active && session.remaining < usize::from(MONSTER_COUNT) => {
                "PAUSED    /    Click to resume".into()
            }
            Self::Guide if !session.active => {
                "CLICK TO START    /    Rip center chest-arms to kill".into()
            }
            Self::Keys if !session.active => {
                "LMB Rip or Swing   RMB Rip / Throw / Pickup   Shift Dash   Space Jump   V View   Q Shoulder   Enter Reset"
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
            _ => String::new(),
        }
    }
}

fn center(bottom: Val) -> Node {
    Node {
        position_type: PositionType::Absolute,
        bottom,
        left: percent(50),
        margin: UiRect::left(px(-420)),
        padding: UiRect::axes(px(20), px(12)),
        ..default()
    }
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
    let orange = color(0xff_64_31);
    let abs = PositionType::Absolute;
    let mut label = |field, size, node, bg, fg| {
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
            BorderColor::all(orange),
            node,
        ));
    };
    label(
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
    label(
        Field::Guide,
        20.,
        Node {
            width: px(840),
            border: UiRect::top(px(3)),
            ..center(px(64))
        },
        panel,
        Color::WHITE,
    );
    label(
        Field::Keys,
        12.,
        Node {
            width: px(840),
            ..center(px(22))
        },
        panel,
        color(0xc3_df_e6),
    );
    label(
        Field::Feedback,
        23.,
        Node {
            position_type: abs,
            width: px(220),
            left: percent(50),
            padding: UiRect::axes(px(10), px(6)),
            top: percent(16),
            margin: UiRect::left(px(-110)),
            ..default()
        },
        panel,
        color(0xff_d2_4a),
    );
    label(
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
    spawn_reticle(&mut commands);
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

pub fn update(
    session: Res<Session>,
    window: Single<&Window>,
    mut scale: ResMut<UiScale>,
    mut labels: Query<(&Field, &mut Text, &mut Visibility)>,
    mut reticle: ReticleQuery<'_, '_>,
) {
    let session = session.into_inner();
    let window = window.into_inner();
    let factor = (window.width() / 980.).min(window.height() / 540.);
    if (scale.0 - factor.clamp(0.4, 1.)).abs() > f32::EPSILON {
        scale.0 = factor.clamp(0.4, 1.);
    }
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
