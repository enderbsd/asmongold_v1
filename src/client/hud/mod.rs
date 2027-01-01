//! Reactive gameplay HUD plugin: center rip reticle, aliens counter, combo rank, and callouts.

use crate::{
    arena::color,
    schedule::{MatchState, RenderSet, ResetArena},
    weapon::WeaponState,
};
use bevy::{prelude::*, time::Real};
use combat::HitCounter;
use menu::{Screen, ui::Overlay};

#[derive(Message, Clone, Copy, Debug)]
pub struct HitRegistered(pub u16);

#[derive(Message, Clone, Copy, Debug)]
pub struct CombatCallout {
    pub text: &'static str,
    pub duration: f32,
}

impl CombatCallout {
    #[must_use]
    pub const fn new(text: &'static str, duration: f32) -> Self {
        Self { text, duration }
    }
}

#[derive(Resource, Default)]
pub struct CombatHudState {
    pub hit_counter: HitCounter,
    pub callout: &'static str,
    pub callout_timer: f32,
}

#[derive(Component, Clone, Copy)]
enum Field {
    Progress,
    Guide,
    Feedback,
    Keys,
    ReticlePrompt,
    ComboCount,
    ComboRank,
}

#[derive(Component)]
struct ReticleDot;

impl Field {
    fn label(
        self,
        match_state: &MatchState,
        weapon: &WeaponState,
        hud: &CombatHudState,
        overlay: Overlay,
    ) -> String {
        let paused_unfocused = !match_state.active && overlay == Overlay::None;
        match self {
            Self::Progress => format!("ALIENS     /     {} LEFT", match_state.remaining),
            Self::Guide if match_state.remaining == 0 => {
                "ARENA CLEAR    /    Enter to reset".into()
            }
            Self::Guide if paused_unfocused => "PAUSED    /    Click to resume".into(),
            Self::Keys if paused_unfocused => {
                "LMB Rip or 3-Hit Slam   RMB Rip / Throw / Pickup   Shift Evade-Cancel   Space Jump   V View   Q Shoulder   Enter Reset"
                    .into()
            }
            Self::Feedback if match_state.active && hud.callout_timer > 0. => hud.callout.into(),
            Self::ReticlePrompt if match_state.active && weapon.rip.is_some() => {
                "RIPPING...".into()
            }
            Self::ReticlePrompt if match_state.active && weapon.targeted_monster.is_some() => {
                if weapon.held_arm.is_some() {
                    "[RMB] RIP ARM".into()
                } else {
                    "[LMB / RMB] RIP ARM".into()
                }
            }
            Self::ReticlePrompt if match_state.active && weapon.targeted_loose_arm.is_some() => {
                "[RMB] PICK UP ARM".into()
            }
            Self::ComboCount if match_state.active && hud.hit_counter.hits >= 2 => {
                format!("{} HITS", hud.hit_counter.hits)
            }
            Self::ComboRank if match_state.active && !hud.hit_counter.rank().is_empty() => {
                hud.hit_counter.rank().into()
            }
            _ => String::new(),
        }
    }
}

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CombatHudState>()
            .add_message::<HitRegistered>()
            .add_message::<CombatCallout>()
            .add_systems(Startup, setup)
            .add_systems(
                Update,
                (
                    reset_hud,
                    tick_hud_state,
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

fn reset_hud(mut events: MessageReader<ResetArena>, mut hud: ResMut<CombatHudState>) {
    if events.read().next().is_some() {
        *hud = CombatHudState::default();
    }
}

fn tick_hud_state(
    real_time: Res<Time<Real>>,
    match_state: Res<MatchState>,
    mut hud: ResMut<CombatHudState>,
    mut hits: MessageReader<HitRegistered>,
    mut callouts: MessageReader<CombatCallout>,
) {
    for HitRegistered(count) in hits.read() {
        hud.hit_counter.register(*count);
    }
    for callout in callouts.read() {
        hud.callout = callout.text;
        hud.callout_timer = callout.duration;
    }
    let dt = real_time.into_inner().delta_secs().min(0.05);
    if match_state.into_inner().active {
        hud.callout_timer = (hud.callout_timer - dt).max(0.);
        hud.hit_counter.step(dt);
    }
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
    (match_state, weapon, hud, overlay): (
        Res<MatchState>,
        Res<WeaponState>,
        Res<CombatHudState>,
        Res<Overlay>,
    ),
    mut labels: Query<(&Field, &mut Text, &mut Visibility)>,
    mut reticle: ReticleQuery<'_, '_>,
) {
    let match_state = match_state.into_inner();
    let weapon = weapon.into_inner();
    let hud = hud.into_inner();
    let overlay = *overlay.into_inner();

    for (field, mut text, mut visibility) in &mut labels {
        let value = field.label(match_state, weapon, hud, overlay);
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
    vis.set_if_neq(if match_state.active {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    if weapon.rip.is_some() || weapon.targeted_monster.is_some() {
        node.width = px(14);
        node.height = px(14);
        node.margin.left = px(-7);
        node.margin.top = px(-7);
        bg.0 = color(0xff_64_31);
    } else if weapon.held_arm.is_some() {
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
