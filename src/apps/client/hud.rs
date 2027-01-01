use super::{Session, scene::color};
use bevy::prelude::*;
use horde::COUNT;

#[derive(Component, Clone, Copy)]
pub enum Field {
    Progress,
    Guide,
    Feedback,
    Keys,
}

impl Field {
    fn label(self, session: &Session) -> String {
        let horde = &session.horde;
        match self {
            Self::Progress => format!("SWARM     /     {} LEFT", horde.remaining),
            Self::Guide if horde.remaining == 0 => "FIELD CLEAR    /    Enter to reset".into(),
            Self::Guide if !session.active && horde.remaining < usize::from(COUNT) => "PAUSED    /    Click to resume".into(),
            Self::Guide if !session.active => "CLICK TO START    /    Hold left mouse to punch".into(),
            Self::Keys if !session.active => "WASD Move    Shift Sprint    Space Jump    V View    Q Shoulder    Esc Pause    Enter Reset".into(),
            Self::Feedback if session.active && horde.flash > 0. => format!("+{}", horde.last_hits),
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
            ..top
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
        12.,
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
    mut labels: Query<(&Field, &mut Text, &mut Visibility)>,
) {
    let session = session.into_inner();
    let window = window.into_inner();
    let factor = (window.width() / 950.).min(window.height() / 520.);
    if (scale.0 - factor.clamp(0.35, 1.)).abs() > f32::EPSILON {
        scale.0 = factor.clamp(0.35, 1.);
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
}
