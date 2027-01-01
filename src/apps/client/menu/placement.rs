use bevy::math::{IVec2, UVec2};
use bevy::prelude::{Entity, Mut, Resource};
use bevy::window::{Monitor, MonitorSelection, Window, WindowMode, WindowPosition};

use crate::settings;

const SETTING: &str = "window";
const STEADY: u32 = 30;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placement {
    pub monitor: String,
    pub fullscreen: bool,
    pub at: (i32, i32),
    pub size: (u32, u32),
}

impl Placement {
    pub(crate) fn kept() -> Option<Self> {
        Self::read(&settings::get(SETTING)?)
    }

    #[must_use]
    pub fn read(kept: &str) -> Option<Self> {
        // Parse from the right because monitor names may contain commas.
        let mut fields = kept.rsplitn(6, ',');
        let mut next = || fields.next().map(str::trim);
        let (height, width) = (next()?.parse().ok()?, next()?.parse().ok()?);
        let (y, x) = (next()?.parse().ok()?, next()?.parse().ok()?);
        let fullscreen: u8 = next()?.parse().ok()?;
        let monitor = next()?;
        (!monitor.is_empty() && fullscreen <= 1 && width > 0 && height > 0).then(|| Self {
            monitor: monitor.to_owned(),
            fullscreen: fullscreen == 1,
            at: (x, y),
            size: (width, height),
        })
    }

    #[must_use]
    pub fn written(&self) -> String {
        let ((x, y), (width, height)) = (self.at, self.size);
        format!(
            "{},{},{x},{y},{width},{height}",
            self.monitor,
            u8::from(self.fullscreen)
        )
    }
}

type Screen<'a> = (&'a str, IVec2, UVec2);

#[must_use]
pub fn monitor_at<'a>(point: IVec2, monitors: &[Screen<'a>]) -> Option<&'a str> {
    monitors
        .iter()
        .find(|(_, corner, size)| {
            let far = *corner + size.as_ivec2();
            point.cmpge(*corner).all() && point.cmplt(far).all()
        })
        .map(|(name, _, _)| *name)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Restoring {
    // Wait for initial window placement or the window manager can undo the move.
    Monitors,
    // X11 WMs may place the outer frame at `asked`, shifting client area; compensate once on arrival.
    Arriving(IVec2, IVec2, u32),
    Done,
}

const ARRIVE_MOST: u32 = 60;

/// The window's placement: the one it was left in, restored once the monitors are known, and kept again once it
/// has held still.
#[derive(Resource)]
pub struct Kept {
    placement: Option<Placement>,
    fullscreen: bool,
    restoring: Restoring,
    seen: Option<(Placement, u32)>,
    last_raw: Option<(IVec2, UVec2, bool)>,
}

/// The monitors as the window sees them: each by its entity.
pub type Monitors<'a> = [(Entity, &'a Monitor)];

fn position(window: &Window) -> Option<IVec2> {
    match window.position {
        WindowPosition::At(at) => Some(at),
        WindowPosition::Automatic | WindowPosition::Centered(_) => None,
    }
}

fn fullscreen(window: &Window) -> bool {
    window.mode != WindowMode::Windowed
}

impl Kept {
    /// The placement the window was left in, filling its monitor again where it did then.
    #[must_use]
    pub fn load() -> Self {
        let left = Placement::kept();
        let fullscreen = left.as_ref().is_some_and(|left| left.fullscreen);
        Self::new(left, fullscreen)
    }

    #[must_use]
    pub fn new(left: Option<Placement>, fullscreen: bool) -> Self {
        Self {
            restoring: if left.is_some() {
                Restoring::Monitors
            } else {
                Restoring::Done
            },
            placement: left,
            fullscreen,
            seen: None,
            last_raw: None,
        }
    }

    pub fn update(&mut self, window: &mut Mut<Window>, monitors: &Monitors) {
        self.restore(window, monitors);
        self.keep(window, monitors);
    }

    fn restore(&mut self, window: &mut Mut<Window>, monitors: &Monitors) {
        let pos = position(window);
        let from = match (self.restoring, pos) {
            (Restoring::Monitors, Some(from)) => {
                if monitors.is_empty() {
                    return;
                }
                from
            }
            (Restoring::Arriving(asked, from, frames), position) => {
                self.restoring = match position {
                    Some(arrived) if arrived != asked && arrived != from => {
                        let corrected = asked * 2 - arrived;
                        window.position = WindowPosition::At(corrected);
                        Restoring::Done
                    }
                    _ if frames >= ARRIVE_MOST => Restoring::Done,
                    _ => Restoring::Arriving(asked, from, frames + 1),
                };
                return;
            }
            _ => return,
        };
        self.restoring = Restoring::Done;
        let on = self.placement.clone().and_then(|left| {
            let (monitor, _) = monitors
                .iter()
                .find(|(_, m)| m.name.as_deref() == Some(left.monitor.as_str()))?;
            Some((left, *monitor))
        });
        match on {
            Some((_, monitor)) if self.fullscreen => {
                window.mode = WindowMode::BorderlessFullscreen(MonitorSelection::Entity(monitor));
            }
            Some((left, _)) => {
                let asked = IVec2::new(left.at.0, left.at.1);
                window.position = WindowPosition::At(asked);
                window
                    .resolution
                    .set_physical_resolution(left.size.0, left.size.1);
                self.restoring = Restoring::Arriving(asked, from, 0);
            }
            None if self.fullscreen => {
                window.mode = WindowMode::BorderlessFullscreen(MonitorSelection::Current);
            }
            None => {}
        }
    }

    fn keep(&mut self, window: &Window, monitors: &Monitors) {
        if self.restoring != Restoring::Done {
            return;
        }
        let Some(corner) = position(window) else {
            return;
        };
        let size = window.physical_size();
        if size.x == 0 || size.y == 0 {
            return;
        }
        let raw = (corner, size, fullscreen(window));
        if self.last_raw == Some(raw)
            && self
                .seen
                .as_ref()
                .is_some_and(|(_, frames)| *frames > STEADY)
        {
            return;
        }
        let Some(now) = placed(window, corner, size, monitors, self.placement.as_ref()) else {
            return;
        };
        let steady = match &self.seen {
            Some((was, frames)) if *was == now => frames.saturating_add(1),
            _ => 0,
        };
        if steady == STEADY && self.placement.as_ref() != Some(&now) {
            settings::keep(SETTING, Some(&now.written()));
            self.placement = Some(now.clone());
        }
        self.seen = Some((now, steady));
        self.last_raw = Some(raw);
    }
}

fn placed(
    window: &Window,
    corner: IVec2,
    size: UVec2,
    monitors: &Monitors,
    windowed: Option<&Placement>,
) -> Option<Placement> {
    let screens: Vec<Screen<'_>> = monitors
        .iter()
        .filter_map(|(_, m)| Some((m.name.as_deref()?, m.physical_position, m.physical_size())))
        .collect();
    let covered = match window.mode {
        WindowMode::BorderlessFullscreen(MonitorSelection::Entity(covered)) => monitors
            .iter()
            .find(|(entity, _)| *entity == covered)
            .and_then(|(_, m)| m.name.clone()),
        _ => None,
    };
    let middle = corner + (size / 2).as_ivec2();
    let monitor = covered.or_else(|| monitor_at(middle, &screens).map(str::to_owned))?;
    let fullscreen = fullscreen(window);
    Some(match windowed {
        Some(was) if fullscreen => Placement {
            monitor,
            fullscreen,
            ..was.clone()
        },
        _ => Placement {
            monitor,
            fullscreen,
            at: (corner.x, corner.y),
            size: (size.x, size.y),
        },
    })
}
