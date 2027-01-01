use super::{Session, scene::color};
use bevy::prelude::*;
use drill::{MAGAZINE, PLATES};

#[derive(Component, Clone, Copy)]
pub enum Field {
    Progress,
    Time,
    Ammo,
    Guide,
    Reticle,
    Keys,
}

impl Field {
    fn label(self, session: &Session) -> String {
        let drill = &session.drill;
        match self {
            Self::Progress => format!("RANGE 04  /  {:02} of {PLATES:02}", drill.hits()),
            Self::Time => format!("TIME  {:05.2}", drill.elapsed),
            Self::Ammo if !session.active || drill.finished() => String::new(),
            Self::Ammo if drill.reload > 0. => "RELOADING".into(),
            Self::Ammo => format!("{:02} / {MAGAZINE}", drill.ammo),
            Self::Guide if drill.finished() => format!(
                "RANGE CLEAR   /   {:.2} s   /   {} SHOTS   /   BEST {:.2} s",
                drill.elapsed,
                drill.shots,
                drill.best.unwrap_or_default()
            ),
            Self::Guide if !session.active && drill.elapsed > 0. => {
                "PAUSED   /   Click to resume".into()
            }
            Self::Guide if !session.active => "CLICK TO START   /   Hit all eight targets".into(),
            Self::Keys if drill.finished() => "Press Enter to try again".into(),
            Self::Keys if !session.active => {
                "WASD  Move    SHIFT  Sprint    SPACE  Jump    LMB  Fire    R  Reload    ESC  Pause"
                    .into()
            }
            Self::Reticle if drill.hit > 0. => "×".into(),
            Self::Reticle => "+".into(),
            _ => String::new(),
        }
    }
}

fn center(bottom: Val) -> Node {
    Node {
        position_type: PositionType::Absolute,
        bottom,
        left: percent(50),
        margin: UiRect::left(px(-368)),
        padding: UiRect::axes(px(20), px(12)),
        ..default()
    }
}

pub fn setup(mut commands: Commands) {
    let panel = Color::srgba(0.03, 0.065, 0.10, 0.92);
    let orange = color(0xff_64_31);
    let abs = PositionType::Absolute;
    let top = Node {
        position_type: abs,
        top: px(22),
        padding: UiRect::axes(px(16), px(10)),
        ..default()
    };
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
            left: px(22),
            border: UiRect::left(px(5)),
            ..top.clone()
        },
        panel,
        Color::WHITE,
    );
    label(
        Field::Time,
        18.,
        Node {
            right: px(22),
            ..top
        },
        panel,
        Color::WHITE,
    );
    label(
        Field::Ammo,
        24.,
        Node {
            position_type: abs,
            right: px(22),
            bottom: px(22),
            padding: UiRect::axes(px(16), px(8)),
            border: UiRect::right(px(5)),
            ..default()
        },
        panel,
        Color::WHITE,
    );
    label(
        Field::Guide,
        20.,
        Node {
            width: px(736),
            border: UiRect::top(px(3)),
            ..center(px(64))
        },
        panel,
        Color::WHITE,
    );
    label(
        Field::Keys,
        14.,
        Node {
            width: px(736),
            ..center(px(22))
        },
        panel,
        color(0xc3_df_e6),
    );
    label(
        Field::Reticle,
        26.,
        Node {
            position_type: abs,
            width: percent(100),
            top: percent(50),
            margin: UiRect::top(px(-16.)),
            ..default()
        },
        Color::NONE,
        Color::WHITE,
    );
}

pub fn update(
    session: Res<Session>,
    window: Single<&Window>,
    mut scale: ResMut<UiScale>,
    mut labels: Query<(&Field, &mut Text, &mut TextColor, &mut Visibility)>,
) {
    let session = session.into_inner();
    let window = window.into_inner();
    let factor = (window.width() / 950.).min(window.height() / 520.);
    if (scale.0 - factor.clamp(0.35, 1.)).abs() > f32::EPSILON {
        scale.0 = factor.clamp(0.35, 1.);
    }
    for (field, mut text, mut ink, mut visibility) in &mut labels {
        let value = field.label(session);
        if matches!(field, Field::Reticle) {
            ink.set_if_neq(TextColor(if session.drill.hit > 0. {
                color(0xff_d0_42)
            } else {
                Color::WHITE
            }));
        }
        visibility.set_if_neq(if value.is_empty() {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
        if text.0 != value {
            text.0 = value;
        }
    }
}
