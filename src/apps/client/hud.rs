use super::{Session, scene::color};
use bevy::prelude::*;
use drill::{Impact, ROUNDS};

#[derive(Component, Clone, Copy)]
pub enum Field {
    Progress,
    Time,
    Status,
    Guide,
    Feedback,
    Keys,
}

impl Field {
    fn label(self, session: &Session) -> String {
        let drill = &session.drill;
        match self {
            Self::Progress => format!("RING 04    /    ROUND {} OF {ROUNDS}", drill.round),
            Self::Time => format!("{:05.2} s", drill.elapsed),
            Self::Status if session.fighting() => format!("YOU  {}     /     RIVAL  {}", drill.health, drill.rival),
            Self::Guide if drill.health == 0 => "KNOCKED OUT".into(),
            Self::Guide if drill.finished() => format!("VICTORY    /    {:.2} s    /    BEST {:.2} s", drill.elapsed, drill.best.unwrap_or_default()),
            Self::Guide if !session.active && drill.elapsed > 0. => "PAUSED    /    Click to resume".into(),
            Self::Guide if !session.active => "CLICK TO SPAR    /    Win three rounds".into(),
            Self::Guide if drill.rival == 0 => "ROUND WON".into(),
            Self::Keys if drill.finished() => "Enter   Restart".into(),
            Self::Keys if !session.active => "WASD Move  Shift Sprint  Space Jump  LMB Punch  RMB Guard  V View  Q Side  Esc Pause".into(),
            Self::Feedback if !session.fighting() => String::new(),
            Self::Feedback if drill.flash > 0. => match drill.last {
                Impact::Blocked => "BLOCK".into(),
                Impact::Hurt => "-1".into(),
                Impact::Landed => "HIT".into(),
                Impact::None => String::new(),
            },
            Self::Feedback if drill.guarded => "GUARD".into(),
            Self::Feedback if drill.windup() > 0. => "BLOCK!".into(),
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
        Field::Status,
        20.,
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
        13.,
        Node {
            width: px(736),
            ..center(px(22))
        },
        panel,
        color(0xc3_df_e6),
    );
    label(
        Field::Feedback,
        21.,
        Node {
            position_type: abs,
            width: px(112),
            left: percent(50),
            padding: UiRect::axes(px(6), px(5)),
            top: percent(19),
            margin: UiRect::left(px(-56)),
            ..default()
        },
        panel,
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
        if matches!(field, Field::Feedback) {
            ink.set_if_neq(TextColor(
                if session.drill.last == Impact::Hurt && session.drill.flash > 0. {
                    color(0xff_42_20)
                } else {
                    Color::WHITE
                },
            ));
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
