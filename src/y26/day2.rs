use std::collections::HashMap;

use crate::day::{read_day_input, Day, InputType, Part};

const YEAR_ID: u8 = 26;
const DAY_ID: u8 = 2;

pub struct Day2 {}

impl Day for Day2 {
    fn run(&self, part: Part, input_type: InputType) -> i64 {
        let input = read_day_input(YEAR_ID, DAY_ID, &part, &input_type);

        let distances: HashMap<(char, char), u8> = HashMap::from([
            (('r', 'o'), 1),
            (('r', 'y'), 2),
            (('r', 'g'), 3),
            (('r', 'b'), 4),
            (('r', 'v'), 5),
            (('r', 'r'), 6),

            (('o', 'y'), 1),
            (('o', 'g'), 2),
            (('o', 'b'), 3),
            (('o', 'v'), 4),
            (('o', 'r'), 5),
            (('o', 'o'), 6),

            (('y', 'g'), 1),
            (('y', 'b'), 2),
            (('y', 'v'), 3),
            (('y', 'r'), 4),
            (('y', 'o'), 5),
            (('y', 'y'), 6),

            (('g', 'b'), 1),
            (('g', 'v'), 2),
            (('g', 'r'), 3),
            (('g', 'o'), 4),
            (('g', 'y'), 5),
            (('g', 'g'), 6),

            (('b', 'v'), 1),
            (('b', 'r'), 2),
            (('b', 'o'), 3),
            (('b', 'y'), 4),
            (('b', 'g'), 5),
            (('b', 'b'), 6),

            (('v', 'r'), 1),
            (('v', 'o'), 2),
            (('v', 'y'), 3),
            (('v', 'g'), 4),
            (('v', 'b'), 5),
            (('v', 'v'), 6),
        ]);

        match part {
            Part::One => part1(&input, &distances),
            Part::Two => part2(&input)
        }
    }
}

fn part1(input: &Vec<String>, distances: &HashMap<(char, char), u8>) -> i64 {
    let mut distance_travelled: i64 = 0;
    let mut current_waypoint = 'r';

    for next_waypoint in input.first().unwrap().chars() {
        let distance = distances.get(&(current_waypoint, next_waypoint)).unwrap();
        distance_travelled += *distance as i64;
        current_waypoint = next_waypoint;
    }

    distance_travelled
}

fn part2(input: &Vec<String>) -> i64 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day2_part1_example_input() {
        const EXPECTED_ANSWER: i64 = 16;

        let day2 = Day2 {};
        let answer = day2.run(Part::One, InputType::Example);

        assert_eq!(answer, EXPECTED_ANSWER);
    }

    #[test]
    fn day2_part1_custom_input() {
        const EXPECTED_ANSWER: i64 = 3756;

        let day2 = Day2 {};
        let answer = day2.run(Part::One,InputType::Custom);

        assert_eq!(answer, EXPECTED_ANSWER);
    }

    #[test]
    fn day2_part2_example_input() {
        const EXPECTED_ANSWER: i64 = 0;

        let day2 = Day2 {};
        let answer = day2.run(Part::Two, InputType::Example);

        assert_eq!(answer, EXPECTED_ANSWER);
    }

    #[test]
    fn day2_part2_custom_input() {
        const EXPECTED_ANSWER: i64 = 0;

        let day2 = Day2 {};
        let answer = day2.run(Part::Two,InputType::Custom);
        
        assert_eq!(answer, EXPECTED_ANSWER);
    }
}