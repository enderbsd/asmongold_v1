//! Procedural 512x512 tiled architectural window facade texture (zero external image files).

use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

const SIZE: usize = 512;
const CELLS: usize = 4;
const CELL: usize = SIZE / CELLS;

/// Generate a crisp 4x4 bay repeating skyscraper facade texture with mullions, glass, and lit panes.
#[must_use]
pub fn build_facade_image() -> Image {
    let mut data = vec![0_u8; SIZE * SIZE * 4];
    for y in 0..SIZE {
        let row = y / CELL;
        let ly = y % CELL;
        for x in 0..SIZE {
            let col = x / CELL;
            let lx = x % CELL;
            let in_pane = (16..CELL - 16).contains(&lx) && (22..CELL - 24).contains(&ly);
            let sill = (14..CELL - 14).contains(&lx) && (CELL - 24..CELL - 18).contains(&ly);
            let lintel = (14..CELL - 14).contains(&lx) && (16..22).contains(&ly);

            let rgba = if in_pane {
                let hash = ((row * 31 + col * 17 + 7) * 2_654_435_761) >> 24;
                let fy = f32::from(u16::try_from(ly - 22).unwrap_or(0)) / 82.0;
                if hash % 10 < 3 {
                    // Warm softly lit interior office pane.
                    let warm = 0.88 + 0.12 * (1.0 - fy);
                    #[expect(
                        clippy::cast_possible_truncation,
                        clippy::cast_sign_loss,
                        reason = "clamped 0..255 pixel channel"
                    )]
                    let r = (242.0 * warm).clamp(0., 255.) as u8;
                    #[expect(
                        clippy::cast_possible_truncation,
                        clippy::cast_sign_loss,
                        reason = "clamped 0..255 pixel channel"
                    )]
                    let g = (224.0 * warm).clamp(0., 255.) as u8;
                    #[expect(
                        clippy::cast_possible_truncation,
                        clippy::cast_sign_loss,
                        reason = "clamped 0..255 pixel channel"
                    )]
                    let b = (186.0 * warm).clamp(0., 255.) as u8;
                    [r, g, b, 255]
                } else if hash % 10 == 4 {
                    // Cool daylight-lit office pane.
                    [168, 198, 218, 255]
                } else {
                    // Dark sky-reflective glass with subtle vertical sky gradient.
                    let sky = 0.65 + 0.35 * (1.0 - fy);
                    #[expect(
                        clippy::cast_possible_truncation,
                        clippy::cast_sign_loss,
                        reason = "clamped 0..255 pixel channel"
                    )]
                    let r = (66.0 * sky).clamp(0., 255.) as u8;
                    #[expect(
                        clippy::cast_possible_truncation,
                        clippy::cast_sign_loss,
                        reason = "clamped 0..255 pixel channel"
                    )]
                    let g = (84.0 * sky).clamp(0., 255.) as u8;
                    #[expect(
                        clippy::cast_possible_truncation,
                        clippy::cast_sign_loss,
                        reason = "clamped 0..255 pixel channel"
                    )]
                    let b = (104.0 * sky).clamp(0., 255.) as u8;
                    [r, g, b, 255]
                }
            } else if sill {
                // Crisp sunlit window sill highlight.
                [248, 248, 248, 255]
            } else if lintel {
                // Subtle recessed overhang shadow above window.
                [172, 172, 176, 255]
            } else if ly < 5 || ly > CELL - 5 {
                // Horizontal floor spandrel seam.
                [202, 202, 206, 255]
            } else {
                // Neutral white mullion/masonry so vertex architectural color shines through cleanly.
                [238, 238, 238, 255]
            };

            let idx = (y * SIZE + x) * 4;
            data[idx..idx + 4].copy_from_slice(&rgba);
        }
    }

    let size = u32::try_from(SIZE).unwrap_or(512);
    let mut image = Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    });
    image
}
