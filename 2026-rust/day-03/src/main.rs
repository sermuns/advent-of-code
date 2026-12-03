use rstest::*;

fn main() {
    let input = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input")).unwrap();
    dbg!(count_num_squares(&input));
}

fn is_tree(y: usize, x: usize, map: &[&str]) -> bool {
    // FUCKING FUCKED UP
    map.get(y)
        .is_some_and(|row| row.chars().nth(x).is_some_and(|c| c == '#'))
}

fn find_num_squares_from_this_start(top_y: usize, left_x: usize, map: &[&str]) -> usize {
    if !is_tree(top_y, left_x, map) {
        return 0;
    }

    let mut num = 0;

    for offset in 1..map.len() {
        if [(0, offset), (offset, 0), (offset, offset)]
            .into_iter()
            .all(|(dy, dx)| is_tree(top_y + dy, left_x + dx, map))
        {
            // println!(
            //     "square at tl=({},{}), br=({},{})",
            //     top_y,
            //     left_x,
            //     top_y + offset,
            //     left_x + offset
            // );
            num += 1;
        }
    }

    num
}

fn count_num_squares(input: &str) -> usize {
    let map: Vec<_> = input.trim().lines().collect();

    let mut num_squares = 0;

    for y in 0..map.len() {
        for x in 0..map[0].chars().count() {
            num_squares += find_num_squares_from_this_start(y, x, &map);
        }
    }

    num_squares
}

#[rstest]
#[case(
    "#...#
.....
.....
.....
#...#",
    1
)]
#[case(
    ".#..#
.....
.....
.#..#
.....",
    1
)]
#[case(
    ".....
.....
.##..
.##..
.....",
    1
)]
#[case::hard1(
    "#.###
.##.#
##.##
.#.#.
.##.#",
    1
)]
#[case(
    "#..#
.##.
.##.
#..#",
    2
)]
#[case(
    "#...#
.....
..#.#
.....
#.#.#",
    2
)]
#[case(
    "#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
    2
)]
#[case(
    ".##..
.##.#
.....
#.##.
..##.",
    2
)]
#[case::hard2(
    "#.#.#
.....
#.#.#
.....
#.#.#",
    5
)]
#[case::hard3(
    "#####
#####
#####
#####
#####",
    30
)]
#[case::sanity(
    "##
##", 1
)]
fn inline_tests(#[case] input: &str, #[case] expected_num_squares: usize) {
    assert_eq!(count_num_squares(input), expected_num_squares);
}
