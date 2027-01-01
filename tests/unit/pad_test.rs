use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use bevy::math::Vec2;
use menu::input::actions::{Action, actions};
use menu::input::pad::{Button, PadState, ignored_devices, stick};
use menu::ui::{Overlay, settings_toggled};

fn no_keys() -> ButtonInput<KeyCode> {
    ButtonInput::default()
}

#[test]
fn a_stick_is_still_in_its_dead_zone_and_whole_at_its_rim() {
    assert_eq!(stick(Vec2::new(0.1, -0.1)), Vec2::ZERO);
    let full = stick(Vec2::new(0.0, 1.0));
    assert!((full.y - 1.0).abs() < 1e-6 && full.x == 0.0, "{full}");
    let half = stick(Vec2::new(0.5, 0.0));
    assert!(
        half.x > 0.0 && half.x < 0.5,
        "small tilts are finer than the travel: {half}"
    );
    let diagonal = stick(Vec2::new(1.0, 1.0));
    assert!((diagonal.length() - 1.0).abs() < 1e-6, "{diagonal}");
}

#[test]
fn a_button_is_pressed_only_on_the_frame_it_goes_down() {
    let mut down = PadState::default();
    down.hold(Button::A);
    let first = down.after(&PadState::default());
    assert!(first.held(Button::A) && first.pressed(Button::A));
    let second = down.after(&first);
    assert!(second.held(Button::A) && !second.pressed(Button::A));
}

#[test]
fn two_pads_merge_into_either_ones_buttons_and_the_further_stick() {
    let mut one = PadState::at(Vec2::new(0.2, 0.0), Vec2::ZERO, (0.3, 0.0));
    one.hold(Button::A);
    let mut other = PadState::at(Vec2::new(0.0, -0.9), Vec2::ZERO, (0.1, 0.8));
    other.hold(Button::B);
    one.merge(&other);
    assert_eq!(one.left, Vec2::new(0.0, -0.9));
    assert_eq!(one.triggers, (0.3, 0.8));
    assert!(one.held(Button::A) && one.held(Button::B));
    assert!(!PadState::default().active() && one.active());
}

#[test]
fn a_key_and_its_pad_button_ask_for_the_same_action() {
    for action in Action::ALL {
        let mut pad = PadState::default();
        pad.hold(action.button());
        let by_pad = actions(&no_keys(), &pad.after(&PadState::default()));
        assert!(by_pad.just(action), "{action:?} by pad");
        // A button asks only for what is bound to it.
        let bound = Action::ALL.iter().filter(|a| a.button() == action.button());
        assert_eq!(
            Action::ALL.iter().filter(|a| by_pad.just(**a)).count(),
            bound.count()
        );
        if let Some(key) = action.key() {
            let mut keys = no_keys();
            keys.press(key);
            assert_eq!(
                actions(&keys, &PadState::default()),
                by_pad,
                "{action:?} by key"
            );
        }
    }
    assert!(!actions(&no_keys(), &PadState::default()).just(Action::Back));
}

#[test]
fn the_left_stick_steps_the_focus_once_a_lean() {
    let rest = PadState::default();
    let down = PadState::at(Vec2::new(0.0, -1.0), Vec2::ZERO, (0.0, 0.0));
    let leaning = down.after(&rest);
    assert!(actions(&no_keys(), &leaning).just(Action::FocusDown));
    assert!(!actions(&no_keys(), &down.after(&leaning)).just(Action::FocusDown));
    assert!(actions(&no_keys(), &down.after(&rest.after(&leaning))).just(Action::FocusDown));
}

#[test]
fn start_and_b_open_and_close_the_settings() {
    let pressed = |button| {
        let mut pad = PadState::default();
        pad.hold(button);
        actions(&no_keys(), &pad.after(&PadState::default()))
    };
    let mut overlay = Overlay::None;
    for (button, then) in [
        (Button::Start, Overlay::Settings),
        (Button::B, Overlay::None),
        (Button::B, Overlay::Settings),
        (Button::Start, Overlay::None),
    ] {
        let asked = pressed(button);
        if asked.just(Action::Back) || asked.just(Action::Settings) {
            overlay = settings_toggled(overlay);
        }
        assert_eq!(overlay, then, "{button:?}");
    }
    assert_eq!(settings_toggled(Overlay::About), Overlay::None);
}

#[test]
fn steams_list_of_devices_to_leave_alone_is_read_by_vendor_and_product() {
    assert_eq!(
        ignored_devices("0x28DE/0x1205,0x28de/0x1142, 0x054C/0x0CE6"),
        [(0x28de, 0x1205), (0x28de, 0x1142), (0x054c, 0x0ce6)]
    );
    assert_eq!(ignored_devices(""), []);
    assert_eq!(ignored_devices("nonsense,0x28DE"), []);
}
