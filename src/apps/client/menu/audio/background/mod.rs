use super::{Mixer, TrackId, Voice, mixer::Group};

pub const TITLE_SCREEN: TrackId = TrackId(include_bytes!("title_screen.ogg"));

const FADE_SECONDS: f32 = 1.5;

#[derive(Default)]
pub struct Background {
    target: Option<TrackId>,
    tracks: Vec<Voice>,
    /// The next voice's id: what its player is found by.
    next: u32,
}

impl Background {
    pub fn select(&mut self, target: Option<TrackId>, mixer: Mixer) {
        self.target = target;
        let Some(source) = target else {
            return;
        };
        if self.tracks.iter().any(|voice| voice.track == source) {
            return;
        }
        // If interrupted mid-crossfade, keep only the louder outgoing track.
        if let Some((keep, _)) = self
            .tracks
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.level.total_cmp(&b.1.level))
        {
            let kept = self.tracks.swap_remove(keep);
            self.tracks.clear();
            self.tracks.push(kept);
        }
        self.tracks
            .push(Voice::new(self.next, source, Group::Background, 0.0, mixer));
        self.next = self.next.wrapping_add(1);
    }

    pub fn fade(&mut self, dt: f32, mixer: Mixer) {
        let step = dt / FADE_SECONDS;
        self.tracks.retain_mut(|voice| {
            if self.target == Some(voice.track) {
                if voice.level < 1.0 {
                    voice.set_level((voice.level + step).min(1.0), mixer);
                }
                true
            } else if voice.level <= step {
                false
            } else {
                voice.set_level(voice.level - step, mixer);
                true
            }
        });
    }

    pub fn apply_mixer(&mut self, mixer: Mixer) {
        for voice in &mut self.tracks {
            voice.apply_mixer(mixer);
        }
    }

    /// The voices playing, each by its id.
    pub fn voices(&self) -> impl Iterator<Item = &Voice> {
        self.tracks.iter()
    }

    #[must_use]
    pub fn levels(&self, track: TrackId) -> Vec<f32> {
        self.tracks
            .iter()
            .filter(|voice| voice.track == track)
            .map(|voice| voice.volume)
            .collect()
    }
}
