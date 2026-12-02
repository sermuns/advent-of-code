use rstest::*;

pub fn find_distance(program: &str) -> usize {
    let mut waypoints = "roygbv".chars().cycle();

    let mut distance = 0;

    for waypoint in program.chars() {
        let offset = waypoints.position(|w| w == waypoint).unwrap();
        // HACK: FUCKING HACK
        for _ in 0..5 {
            waypoints.next();
        }

        if offset == 0 {
            distance += 6;
        } else {
            distance += offset;
        }
        println!("{waypoint:?}, {distance:?}");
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
