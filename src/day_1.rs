use std::collections::HashMap;

use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;

type Input = HashMap<u64, usize>;

#[aoc_generator(day1)]
fn parse(input: &str) -> Input {
    input.lines().map(|line| line.parse().unwrap()).counts()
}

#[aoc(day1, part1)]
fn part1(input: &Input) -> String {
    let mut input = input.clone();
    let mut res = 1;

    for _ in 0..3 {
        let (v, count) = input.iter_mut().max_by_key(|(_k, v)| **v).unwrap();
        *count = 0;
        res *= *v;
    }

    format!("{res}")
}

#[aoc(day1, part2)]
fn part2(input: &Input) -> String {
    let mut input = input.clone();
    let mut res = 1;

    for _ in 0..3 {
        let (v, count) = input.iter_mut().min_by_key(|(_k, v)| **v).unwrap();
        *count = usize::MAX;
        res *= *v;
    }

    format!("{res}")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../example/day1.txt");

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), "186276");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), "193050");
    }
}
