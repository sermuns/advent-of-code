use rstest::*;
use std::fs;

fn main() {
    let program = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input")).unwrap();

    dbg!(find_distance(program.trim()));
}

fn find_distance(program: &str) -> usize {
    let mut waypoints = "roygbv".chars().cycle();
    let mut distance = 0;

    for waypoint in program.chars() {
        let offset = waypoints.position(|w| w == waypoint).unwrap();
        if offset == 0 {
            distance += 6;
        } else {
            distance += offset;
        }
    }

    distance
}

#[rstest]
#[case::roygbv("roygbv", 11)]
#[case::vbgyor("vbgyor", 30)]
#[case::vvvvvv("vvvvvv", 35)]
#[case::r("r", 6)]
#[case::o("o", 1)]
#[case::y("y", 2)]
#[case::g("g", 3)]
#[case::b("b", 4)]
#[case::v("v", 5)]
fn inlines(#[case] program: &str, #[case] expected_distance: usize) {
    assert_eq!(find_distance(program), expected_distance);
}
