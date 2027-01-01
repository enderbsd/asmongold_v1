//! Rip count, focus prompt and availability reticle.

use crate::{
    arena::color,
    player::PlayerMotion,
    schedule::{MatchState, RenderSet},
    weapon::RipState,
};
use bevy::prelude::*;
use menu::{Screen, ui::Overlay};

#[derive(Component, Clone, Copy)]
enum Field {
    Progress,
    Guide,
    Keys,
}

#[derive(Component)]
struct ReticleDot;

impl Field {
    fn label(self, match_state: &MatchState, overlay: Overlay) -> String {
        let paused_unfocused = !match_state.active && overlay == Overlay::None;
        match self {
            Self::Progress => format!("ARMS RIPPED     /     {}", match_state.ripped),
            Self::Guide if paused_unfocused => "PAUSED    /    Click to resume".into(),
            Self::Keys if paused_unfocused => {
                "LMB Rip chest arm   Shift Dash/Boost   Space Tap Jump / Hold Fly   V View   Q Shoulder   Enter Reset"
                    .into()
            }
            _ => String::new(),
        }
    }
}

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup).add_systems(
            Update,
            (
                hide.run_if(in_state(Screen::Title)),
                update.run_if(in_state(Screen::Playing)),
            )
                .chain()
                .in_set(RenderSet::Hud),
        );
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

fn setup(mut commands: Commands) {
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

type Shown = Or<(With<Field>, With<ReticleDot>)>;

fn hide(mut shown: Query<&mut Visibility, Shown>) {
    for mut visibility in &mut shown {
        visibility.set_if_neq(Visibility::Hidden);
    }
}

fn update(
    (match_state, rip, motion, overlay): (
        Res<MatchState>,
        Res<RipState>,
        Res<PlayerMotion>,
        Res<Overlay>,
    ),
    mut labels: Query<(&Field, &mut Text, &mut Visibility)>,
    mut reticle: ReticleQuery<'_, '_>,
) {
    let match_state = match_state.into_inner();
    let rip = rip.into_inner();
    let motion = motion.into_inner();
    let overlay = *overlay.into_inner();

    for (field, mut text, mut visibility) in &mut labels {
        let value = field.label(match_state, overlay);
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
    vis.set_if_neq(if match_state.active && rip.active.is_none() {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    if motion.flight.is_charging_committed() {
        let size = 8. + 10. * motion.flight.charge_progress();
        node.width = px(size);
        node.height = px(size);
        node.margin.left = px(-size * 0.5);
        node.margin.top = px(-size * 0.5);
        bg.0 = color(0x80_ff_ff);
    } else if motion.flight.is_flying() {
        node.width = px(10);
        node.height = px(10);
        node.margin.left = px(-5);
        node.margin.top = px(-5);
        bg.0 = color(0x80_ff_ff);
    } else if rip.target.is_some() {
        node.width = px(14);
        node.height = px(14);
        node.margin.left = px(-7);
        node.margin.top = px(-7);
        bg.0 = color(0xff_bc_38);
    } else {
        node.width = px(8);
        node.height = px(8);
        node.margin.left = px(-4);
        node.margin.top = px(-4);
        bg.0 = Color::srgba(1., 1., 1., 0.85);
    }
}
