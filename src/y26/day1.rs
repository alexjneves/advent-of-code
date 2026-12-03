use std::{collections::HashMap};

use crate::day::{read_day_input, Day, InputType, Part};

const YEAR_ID: u8 = 26;
const DAY_ID: u8 = 1;

pub struct Day1 {}

impl Day for Day1 {
    fn run(&self, part: Part, input_type: InputType) -> i64 {
        let input = read_day_input(YEAR_ID, DAY_ID, &part, &input_type);

        match part {
            Part::One => solve(&input, false),
            Part::Two => solve(&input, true)
        }
    }
}

fn solve(input: &Vec<String>, least: bool) -> i64 {
    let ids = input.iter().map(|s| s.parse::<u32>().unwrap());

    // id -> count
    let mut counts: HashMap<u32, u32> = HashMap::new();

    for id in ids {
        match counts.get_mut(&id) {
            Some(count) => { *count += 1; },
            None => { counts.insert(id, 1); }
        }
    }

    // [(id, count)]
    let mut counts_arr: Vec<(u32, u32)> = counts.into_iter().collect();

    if least {
        counts_arr.sort_by(|a, b| a.1.cmp(&b.1));
    } else {
        counts_arr.sort_by(|a, b| b.1.cmp(&a.1));
    }

    // take N most common, calculate product
    let result = counts_arr.iter().take(3).fold(1, |acc, v| acc * v.0);

    result as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day1_part1_example_input() {
        const EXPECTED_ANSWER: i64 = 186276;

        let day1 = Day1 {};
        let answer = day1.run(Part::One, InputType::Example);

        assert_eq!(answer, EXPECTED_ANSWER);
    }

    #[test]
    fn day1_part1_custom_input() {
        const EXPECTED_ANSWER: i64 = 558775350;

        let day1 = Day1 {};
        let answer = day1.run(Part::One,InputType::Custom);

        assert_eq!(answer, EXPECTED_ANSWER);
    }

    #[test]
    fn day1_part2_example_input() {
        const EXPECTED_ANSWER: i64 = 193050;

        let day1 = Day1 {};
        let answer = day1.run(Part::Two, InputType::Example);

        assert_eq!(answer, EXPECTED_ANSWER);
    }

    #[test]
    fn day1_part2_custom_input() {
        const EXPECTED_ANSWER: i64 = 85599756;

        let day1 = Day1 {};
        let answer = day1.run(Part::Two,InputType::Custom);
        
        assert_eq!(answer, EXPECTED_ANSWER);
    }
}