//! Real Bevy pipelines without display presentation or vsync. Warm each fixed
//! camera before measuring wall time so pipeline compilation is excluded.
#![forbid(unsafe_code)]
mod capture;
use bevy::{
    app::{AppExit, ScheduleRunnerPlugin},
    camera::RenderTarget,
    prelude::*,
    render::{
        render_resource::{TextureFormat, TextureUsages},
        view::screenshot::{Screenshot, ScreenshotCaptured},
    },
    winit::WinitPlugin,
};
use gameplay::{CityRenderPlugin, CloudPlugin, GameplayPlugin};
use menu::{Screen, fov::Fov, ui::Overlay};
use std::time::{Duration, Instant};

const WARM: usize = 120;
const COUNT: usize = 180;

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.build().disable::<WinitPlugin>())
        .add_plugins(ScheduleRunnerPlugin::run_loop(Duration::ZERO))
        .insert_state(Screen::Playing)
        .init_resource::<Overlay>()
        .init_resource::<Fov>()
        .add_plugins((CityRenderPlugin, CloudPlugin, GameplayPlugin))
        .add_systems(PostStartup, target);
    if std::env::var_os("SWARM_CITY_OUT").is_some() {
        app.add_systems(PostUpdate, photograph.before(TransformSystems::Propagate));
    } else {
        app.add_systems(PostUpdate, sample.before(TransformSystems::Propagate));
    }
    app.run();
}

fn target(
    mut camera: Single<&mut RenderTarget, With<Camera3d>>,
    mut images: ResMut<Assets<Image>>,
) {
    let mut target = Image::new_target_texture(1920, 1080, TextureFormat::Rgba8UnormSrgb, None);
    target.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    **camera = RenderTarget::Image(images.add(target).into());
}

// Fixed world coordinates keep the before/after framing independent of flight speed.
const VIEWS: [(&str, Vec3, Vec3); 4] = [
    ("park", Vec3::new(0., 1.8, 8.), Vec3::new(68., 63., -98.)),
    (
        "street",
        Vec3::new(86., 2., -50.),
        Vec3::new(118., 10., -76.),
    ),
    (
        "fifth",
        Vec3::new(67., 130., 47.),
        Vec3::new(161., 128., -50.),
    ),
    (
        "skyline",
        Vec3::new(-12., 233., 65.),
        Vec3::new(85., 126., -108.),
    ),
];

fn photograph(
    mut commands: Commands,
    mut frame: Local<usize>,
    mut camera: Single<(&mut Transform, &RenderTarget), With<Camera3d>>,
) {
    let index = *frame / WARM;
    let Some(&(name, eye, target)) = VIEWS.get(index) else {
        return;
    };
    *camera.0 = Transform::from_translation(eye).looking_at(target, Vec3::Y);
    *frame += 1;
    if (*frame).is_multiple_of(WARM) {
        let RenderTarget::Image(image) = camera.1 else {
            panic!("expected offscreen camera")
        };
        commands
            .spawn(Screenshot::image(image.handle.clone()))
            .observe(
                move |shot: On<ScreenshotCaptured>, mut exit: MessageWriter<AppExit>| {
                    let dir = std::env::var_os("SWARM_CITY_OUT").expect("capture directory");
                    let path = std::path::PathBuf::from(dir).join(format!("{name}.ppm"));
                    capture::write_ppm(&path, &shot.image);
                    if index + 1 == VIEWS.len() {
                        exit.write(AppExit::Success);
                    }
                },
            );
    }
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
