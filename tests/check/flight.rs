//! Repeatable flight paths using the production shoulder camera, animation and VFX.
use bevy::{
    app::AppExit,
    camera::RenderTarget,
    diagnostic::{DiagnosticsStore, FrameCount},
    prelude::*,
    render::diagnostic::RenderDiagnosticsPlugin,
    time::TimeUpdateStrategy,
};
use combat::FlightPhase;
use gameplay::{FlightRibbon, Player, PlayerInput, PlayerMotion, RenderSet};
use std::time::Duration;

pub(super) fn setup(app: &mut App) {
    let bench = std::env::var_os("SWARM_FLIGHT_BENCH").is_some();
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
        1. / 60.,
    )));
    if bench {
        app.add_plugins(RenderDiagnosticsPlugin)
            .add_systems(
                Update,
                fly::<true>
                    .after(RenderSet::Reset)
                    .before(RenderSet::Camera),
            )
            .add_systems(Update, measure.after(RenderSet::Vfx));
    } else {
        app.add_systems(
            Update,
            fly::<false>
                .after(RenderSet::Reset)
                .before(RenderSet::Camera),
        )
        .add_systems(PostUpdate, capture);
    }
}

const BLOCK: u16 = 120;
fn fly<const BENCH: bool>(
    frames: Res<FrameCount>,
    mut player: Single<&mut Transform, With<Player>>,
    mut motion: ResMut<PlayerMotion>,
    mut input: ResMut<PlayerInput>,
) {
    let frame = u16::try_from(frames.into_inner().0).expect("short capture");
    let (position, yaw, pitch, bank, speed) = if BENCH {
        let t = f32::from(frame % BLOCK) / 60.;
        (Vec3::new(0., 255., 85. - 85. * t), 0., -0.12, 0., 85.)
    } else if frame <= 90 {
        let t = f32::from(frame) / 60.;
        (Vec3::new(0., 350., 85. - t * 85.), 0.5, 0.61, 0., 85.)
    } else if frame <= 120 {
        let t = f32::from(frame) / 60.;
        (Vec3::new(0., 8., 56. - t * 28.), 0., -0.04, 0., 28.)
    } else if frame <= 186 {
        let t = f32::from(frame - 120) / 60.;
        (Vec3::new(-18., 154., 93.5 - t * 85.), 0., -0.16, 0., 85.)
    } else {
        let t = f32::from(frame.min(240) - 186) / 60.;
        let a = t * 1.2;
        let radius = 85. / 1.2;
        let pos = Vec3::new(-18. + radius * (1. - a.cos()), 154., -radius * a.sin());
        (pos, -a + 0.64, 0.08, -0.42, 85.)
    };
    player.translation = position;
    motion.previous = position;
    motion.speed = Quat::from_rotation_y(yaw) * Vec3::NEG_Z * speed;
    motion.flight.velocity = motion.speed;
    motion.flight.phase = if !BENCH && frame > 240 {
        FlightPhase::Falling {
            peak_fall_speed: 0.,
            from_flight: true,
        }
    } else {
        FlightPhase::Flying {
            boost: speed > 30.,
            bank,
        }
    };
    input.yaw = yaw;
    input.pitch = pitch;
}

fn capture(
    mut commands: Commands,
    frames: Res<FrameCount>,
    camera: Single<&RenderTarget, With<Camera3d>>,
) {
    let name = match frames.into_inner().0 {
        90 => "sky",
        120 => "cruise",
        186 => "boost",
        240 => "bank",
        247 => "dissipate",
        _ => return,
    };
    super::capture_view(
        &mut commands,
        camera.into_inner(),
        "SWARM_FLIGHT_OUT",
        name,
        name == "dissipate",
    );
}

// Repeat the same path in alternating blocks, discarding pipeline warmup,
// teleport frames and the delay between GPU submission and timestamp readback.
fn measure(
    frames: Res<FrameCount>,
    mut ribbons: Query<&mut Visibility, With<FlightRibbon>>,
    diagnostics: Res<DiagnosticsStore>,
    mut timings: Local<[Vec<f64>; 2]>,
    mut exit: MessageWriter<AppExit>,
) {
    let frame = u16::try_from(frames.into_inner().0).expect("short capture");
    let enabled = (frame / BLOCK).is_multiple_of(2);
    if !enabled {
        for mut visible in &mut ribbons {
            *visible = Visibility::Hidden;
        }
    }
    if frame > BLOCK && frame % BLOCK >= 30 {
        if enabled {
            assert_eq!(
                ribbons.iter().filter(|v| **v != Visibility::Hidden).count(),
                2
            );
        }
        if let Some(ms) = diagnostics
            .into_inner()
            .iter()
            .find(|d| {
                d.path()
                    .as_str()
                    .ends_with("main_transparent_pass_3d/elapsed_gpu")
            })
            .and_then(bevy::diagnostic::Diagnostic::value)
        {
            timings[usize::from(enabled)].push(ms);
        }
    }
    if frame == 5 * BLOCK {
        let [off, on] = timings.each_mut().map(|samples| {
            assert!(!samples.is_empty(), "GPU timestamp queries unavailable");
            samples.sort_by(f64::total_cmp);
            samples[samples.len() / 2]
        });
        println!(
            "1080p transparent pass GPU median, hidden {off:.4} ms, visible {on:.4} ms, delta {:+.4} ms",
            on - off
        );
        exit.write(AppExit::Success);
    }
}
