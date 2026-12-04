use rstest::*;

fn main() {
    println!("Hello, world!");
}

fn num_instructions_needed(input: &str) -> usize {
    todo!()
}

#[rstest]
#[case("rgbrgbrgbr", 3)]
#[case("?rv", 2)]
#[case("o??v???y", 5)]
#[case("??bg?v??", 4)]
#[case("??b?????", 1)]
#[case("???", 1)]
fn inline(#[case] input: &str, #[case] expected: usize) {
    assert_eq!(num_instructions_needed(input), expected);
}
