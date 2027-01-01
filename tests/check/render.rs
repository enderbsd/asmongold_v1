//! Real Bevy pipelines without display presentation or vsync. Warm each fixed
//! camera before measuring wall time so pipeline compilation is excluded.
#![forbid(unsafe_code)]
use bevy::{
    app::{AppExit, ScheduleRunnerPlugin},
    camera::RenderTarget,
    prelude::*,
    render::render_resource::TextureFormat,
    winit::WinitPlugin,
};
use gameplay::{CityRenderPlugin, CloudPlugin, GameplayPlugin};
use menu::{Screen, fov::Fov, ui::Overlay};
use std::time::{Duration, Instant};

const WARM: usize = 120;
const COUNT: usize = 180;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.build().disable::<WinitPlugin>())
        .add_plugins(ScheduleRunnerPlugin::run_loop(Duration::ZERO))
        .insert_state(Screen::Playing)
        .init_resource::<Overlay>()
        .init_resource::<Fov>()
        .add_plugins((CityRenderPlugin, CloudPlugin, GameplayPlugin))
        .add_systems(PostStartup, target)
        .add_systems(PostUpdate, sample.before(TransformSystems::Propagate))
        .run();
}

fn target(
    mut camera: Single<&mut RenderTarget, With<Camera3d>>,
    mut images: ResMut<Assets<Image>>,
) {
    let target = Image::new_target_texture(1920, 1080, TextureFormat::Rgba8UnormSrgb, None);
    **camera = RenderTarget::Image(images.add(target).into());
}

#[derive(Default)]
struct Run {
    frame: usize,
    last: Option<Instant>,
    times: Vec<f64>,
}

fn sample(
    mut run: Local<Run>,
    mut camera: Single<&mut Transform, With<Camera3d>>,
    mut exit: MessageWriter<AppExit>,
) {
    let aerial = run.frame >= WARM + COUNT;
    let index = run.frame % (WARM + COUNT);
    **camera = if aerial {
        Transform::from_xyz(0., 215., 0.).looking_at(Vec3::new(0., 170., -160.), Vec3::Y)
    } else {
        Transform::from_xyz(0., 2., 3.).looking_at(Vec3::new(0., 33., -95.), Vec3::Y)
    };
    let now = Instant::now();
    if let Some(last) = run.last.replace(now)
        && index >= WARM
    {
        run.times.push((now - last).as_secs_f64() * 1000.);
    }
    run.frame += 1;
    if run.times.len() == COUNT {
        run.times.sort_by(f64::total_cmp);
        let mean =
            run.times.iter().sum::<f64>() / f64::from(u32::try_from(COUNT).expect("small sample"));
        println!(
            "{} 1920x1080, {COUNT} frames, mean {mean:.2} ms ({:.1} fps), median {:.2} ms, p95 {:.2} ms",
            if aerial { "Skyline" } else { "Park" },
            1000. / mean,
            run.times[COUNT / 2],
            run.times[COUNT * 95 / 100 - 1],
        );
        run.times.clear();
        if aerial {
            exit.write(AppExit::Success);
        }
    }
}
