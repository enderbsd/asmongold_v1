use menu::audio::TrackId;
use menu::audio::background::Background;
use menu::audio::mixer::{Channel, Group, Mixer};

static TRACK_A: &[u8] = b"track-a";
static TRACK_B: &[u8] = b"track-b";

fn close(actual: f32, expected: f32) {
    assert!((actual - expected).abs() < 1e-5, "{actual} != {expected}");
}

#[test]
fn channel_settings_round_trip_and_reject_invalid_values() {
    for text in ["0,on", "27,muted", "100,on"] {
        let channel = Channel::read(text).expect("valid channel");
        assert_eq!(channel.written(), text);
    }
    for invalid in ["", "101,on", "-1,muted", "50", "off", "20,unknown"] {
        assert_eq!(Channel::read(invalid), None);
    }
}

const GROUPS: [Group; 3] = [Group::Background, Group::Effects, Group::Gui];

fn channel(mix: &mut Mixer, group: Group) -> &mut Channel {
    match group {
        Group::Background => &mut mix.background,
        Group::Effects => &mut mix.effects,
        Group::Gui => &mut mix.gui,
    }
}

#[test]
fn a_groups_gain_follows_its_own_level_and_the_masters_and_no_other() {
    for group in GROUPS {
        let mut mix = Mixer::default();
        let full = mix.gain(group);
        assert!(full > 0.0, "{group:?} sounds at full");
        channel(&mut mix, group).percent = 40;
        close(mix.gain(group), full * 0.4);
        mix.master.percent = 50;
        close(mix.gain(group), full * 0.2);
        for other in GROUPS {
            if other != group {
                channel(&mut mix, other).percent = 7;
                channel(&mut mix, other).muted = true;
            }
        }
        close(mix.gain(group), full * 0.2);
        channel(&mut mix, group).percent = 0;
        close(mix.gain(group), 0.0);
    }
}

#[test]
fn a_mute_silences_its_group_or_all_of_them_and_lifted_leaves_each_level_as_it_was() {
    let mut mix = Mixer::default();
    mix.master.percent = 50;
    for (group, percent) in GROUPS.into_iter().zip([10, 20, 30]) {
        channel(&mut mix, group).percent = percent;
    }
    let before = GROUPS.map(|group| mix.gain(group));
    mix.effects.muted = true;
    for (group, was) in GROUPS.into_iter().zip(before) {
        let now = if group == Group::Effects { 0.0 } else { was };
        close(mix.gain(group), now);
    }
    mix.master.muted = true;
    mix.effects.muted = false;
    for group in GROUPS {
        close(mix.gain(group), 0.0);
    }
    mix.master.muted = false;
    assert_eq!(GROUPS.map(|group| mix.gain(group)), before);
}

#[test]
fn music_reuses_voices_and_cleans_up_replaced_or_stopped_tracks() {
    let (a, b) = (TrackId(TRACK_A), TrackId(TRACK_B));
    let mixer = Mixer::default();
    let mut music = Background::default();
    music.select(Some(a), mixer);
    music.fade(60.0, mixer);
    music.select(Some(a), mixer);
    music.fade(60.0, mixer);
    assert_eq!(music.levels(a).len(), 1);
    music.select(Some(b), mixer);
    music.fade(60.0, mixer);
    assert_eq!(music.levels(a), Vec::<f32>::new());
    assert_eq!(music.levels(b).len(), 1);
    music.select(None, mixer);
    music.fade(60.0, mixer);
    assert_eq!(music.levels(b), Vec::<f32>::new());
}

#[test]
fn music_fades_in_over_a_second_and_a_half_at_the_mixers_level() {
    let track = TrackId(TRACK_A);
    let mut mixer = Mixer::default();
    let mut music = Background::default();
    music.select(Some(track), mixer);
    close(music.levels(track)[0], 0.0);
    music.fade(0.75, mixer);
    close(music.levels(track)[0], 0.5 * mixer.gain(Group::Background));
    mixer.background.percent = 50;
    music.apply_mixer(mixer);
    close(music.levels(track)[0], 0.5 * mixer.gain(Group::Background));
}
