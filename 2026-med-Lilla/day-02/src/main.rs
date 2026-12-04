use rstest::*;
use std::fs;

fn main() {
    let program = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input")).unwrap();

    dbg!(find_distance(program.trim()));
}

pub fn find_distance(input: &str) -> usize {
    todo!()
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
fn inlines(#[case] input: &str, #[case] expected_distance: usize) {
    assert_eq!(find_distance(input), expected_distance);
}
