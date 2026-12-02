use std::{collections::HashMap, fs};

fn main() {
    let input = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input")).unwrap();

    dbg!(multiply_the_three_least_common(&input));
}

fn multiply_the_three_most_common(input: &str) -> u32 {
    let mut counts = HashMap::<_, u32>::new();

    for line in input.lines() {
        *counts.entry(line).or_default() += 1;
    }

    let most_common = counts.iter().max_by_key(|&(_, count)| count).unwrap().0;

    let second_most_common = counts
        .iter()
        .filter(|&(id, _)| id != most_common)
        .max_by_key(|&(_, count)| count)
        .unwrap()
        .0;

    let third_most_common = counts
        .iter()
        .filter(|&(id, _)| id != most_common && id != second_most_common)
        .max_by_key(|&(_, count)| count)
        .unwrap()
        .0;

    // WTF!!
    [most_common, second_most_common, third_most_common]
        .map(|n| n.parse::<u32>().unwrap())
        .iter()
        .product()
}

fn multiply_the_three_least_common(input: &str) -> u32 {
    let mut counts = HashMap::<_, u32>::new();

    for line in input.lines() {
        *counts.entry(line).or_default() += 1;
    }

    let most_common = counts.iter().min_by_key(|&(_, count)| count).unwrap().0;

    let second_most_common = counts
        .iter()
        .filter(|&(id, _)| id != most_common)
        .min_by_key(|&(_, count)| count)
        .unwrap()
        .0;

    let third_most_common = counts
        .iter()
        .filter(|&(id, _)| id != most_common && id != second_most_common)
        .min_by_key(|&(_, count)| count)
        .unwrap()
        .0;

    // WTF!!
    [most_common, second_most_common, third_most_common]
        .map(|n| n.parse::<u32>().unwrap())
        .iter()
        .product()
}

#[test]
fn first() {
    const INLINE: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    assert_eq!(multiply_the_three_most_common(INLINE), 186276);

    assert_eq!(multiply_the_three_least_common(INLINE), 193050);
}
