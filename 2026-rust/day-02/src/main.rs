use day_02::find_distance;
use std::fs;

fn main() {
    let program = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input")).unwrap();

    dbg!(find_distance(program.trim()));
}
