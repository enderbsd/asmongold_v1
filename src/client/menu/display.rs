//! The window's sizes to choose from, and what the settings ask of the window: a size, or to fill its monitor.

/// The sizes offered, in pixels, smallest first ([`pixels`]).
pub const PRESETS: [[u32; 2]; 10] = [
    [1280, 720],
    [1280, 800],
    [1366, 768],
    [1600, 900],
    [1920, 1080],
    [1920, 1200],
    [2560, 1440],
    [2560, 1600],
    [3440, 1440],
    [3840, 2160],
];

/// What the settings ask of the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    /// Borderless over its monitor, or a window again.
    Fullscreen(bool),
    /// A window of this many pixels.
    Size([u32; 2]),
}

/// The presets a monitor of `monitor` pixels holds.
pub fn sizes(monitor: [u32; 2]) -> impl DoubleEndedIterator<Item = [u32; 2]> {
    PRESETS
        .into_iter()
        .filter(move |size| size[0] <= monitor[0] && size[1] <= monitor[1])
}

/// The preset next below (`steps` negative) or above (positive) a window of `current` pixels, which need be none of
/// them: none past either end of what the monitor holds.
#[must_use]
pub fn step(monitor: [u32; 2], current: [u32; 2], steps: i8) -> Option<[u32; 2]> {
    let current = pixels(current);
    match steps {
        0 => None,
        1.. => sizes(monitor).find(|size| pixels(*size) > current),
        _ => sizes(monitor).rfind(|size| pixels(*size) < current),
    }
}

/// How many pixels a size has: what orders the sizes, so that a step down never gives a window more of them.
#[must_use]
pub fn pixels(size: [u32; 2]) -> u64 {
    u64::from(size[0]) * u64::from(size[1])
}

/// Where a window of `size` asked for at `at` goes to lie within the monitor at `corner` of `monitor` pixels: `at`
/// where it already does, and the monitor's corner where the monitor is the smaller.
#[must_use]
pub fn within(at: [i32; 2], size: [u32; 2], corner: [i32; 2], monitor: [u32; 2]) -> [i32; 2] {
    let axis = |axis: usize| {
        let room = i64::from(monitor[axis]) - i64::from(size[axis]);
        let most = i64::from(corner[axis]) + room.max(0);
        let placed = i64::from(at[axis]).clamp(i64::from(corner[axis]), most);
        i32::try_from(placed).unwrap_or(corner[axis])
    };
    [axis(0), axis(1)]
}
