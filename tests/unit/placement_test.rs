use bevy::math::{IVec2, UVec2};
use menu::placement::{Placement, monitor_at};

#[test]
fn a_placement_is_read_back_as_written_and_a_bad_one_not_at_all() {
    let placement = Placement {
        monitor: "DP-11".into(),
        fullscreen: true,
        at: (-1920, 40),
        size: (1280, 720),
    };
    assert_eq!(Placement::read(&placement.written()), Some(placement));
    let odd = Placement::read("a, b,0,0,0,10,10").expect("a name with a comma");
    assert_eq!(odd.monitor, "a, b");
    for bad in [
        "",
        "DP-1,1,0,0",
        "DP-1,1,0,0,0,720",
        ",0,0,0,10,10",
        "DP-1,2,0,0,10,10",
        "DP-1,b,c,d,e,f",
    ] {
        assert_eq!(Placement::read(bad), None, "{bad}");
    }
}

#[test]
fn a_point_is_on_the_monitor_that_holds_it() {
    let monitors = [
        ("left", IVec2::new(-1920, 0), UVec2::new(1920, 1080)),
        ("right", IVec2::ZERO, UVec2::new(2560, 1440)),
    ];
    assert_eq!(monitor_at(IVec2::new(-1, 500), &monitors), Some("left"));
    assert_eq!(monitor_at(IVec2::ZERO, &monitors), Some("right"));
    assert_eq!(monitor_at(IVec2::new(2560, 0), &monitors), None);
}
