use std::{
    fs::File,
    io::{BufRead, BufReader},
};

fn main() {
    let input_file = File::open("input").unwrap();
    let lines = BufReader::new(input_file).lines();
    let mut dial = 50;
    let mut part_one = 0;
    let mut part_two = 0;

    for (direction, amount) in lines.map_while(|line| line.ok()).map(|line| {
        let (direction_str, amount_str) = line.split_at(1);
        (
            direction_str.bytes().next().unwrap(),
            amount_str.parse::<i32>().unwrap(),
        )
    }) {
        if direction == b'R' {
            part_two += (dial + amount) / 100;
            dial = (dial + amount) % 100;
        } else {
            let reversed = (100 - dial) % 100;
            part_two += (reversed + amount) / 100;
            dial = (dial - amount).rem_euclid(100);
        }
        part_one += i32::from(dial == 0);
    }

    dbg!(&part_one);
    dbg!(&part_two);
}
