mod day1;
mod day2;

use std::fs;

fn main() {
    let result =
        fs::read_to_string("/Users/rsandtner/develop/sandbox/aoc_2026/src/input/day1_1.txt")
            .map(|input| day1::solve_day1_2(input.as_str()))
            .unwrap();

    println!("{result}");
}

