use rstest::*;

fn main() {
    count_num_squares(
        "#...#
.....
.....
.....
#...#",
    );
}

fn find_square_right_x(x: usize, y: usize, map: &[&str]) -> Option<usize> {
    // BUG: skip off-by-one?
    for (offset_x, c) in map[y].chars().enumerate().skip(x + 1) {
        if c == '#' {
            return Some(offset_x);
        }
    }
    None
}
fn find_square_below_y(x: usize, y: usize, map: &[&str]) -> Option<usize> {
    // BUG: skip off-by-one?
    for (offset_y, row) in map.iter().skip(y + 1).enumerate() {
        let c = row.chars().nth(x).unwrap();
        if c == '#' {
            return Some(offset_y);
        }
    }
    None
}

fn count_num_squares(input: &str) -> u32 {
    let map: Vec<_> = input.trim().lines().collect();

    let mut num_squares = 0;

    for (y, row) in map.iter().enumerate() {
        for (x, c) in row.chars().enumerate() {
            print!("(x={x},y={y})");
            if c != '#' {
                println!(" not #");
                continue;
            }
            if find_square_below_y(x, y, &map).is_none() {
                println!(" no below");
                continue;
            }
            let Some(right_square_x) = find_square_right_x(x, y, &map) else {
                println!(" no right");
                continue;
            };
            if find_square_below_y(right_square_x, y, &map).is_none() {
                println!(" no below right");
                continue;
            }
            println!(" SQUARE!");
            num_squares += 1;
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
fn inline_tests(#[case] input: &str, #[case] expected_num_squares: u32) {
    assert_eq!(count_num_squares(input), expected_num_squares);
}
