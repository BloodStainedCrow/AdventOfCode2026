use std::{
    cmp::{max, min},
    collections::HashMap,
    ops::RangeInclusive,
};

use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Instruction {
    operand: Op,
    condition: Option<Cond>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    Add(i64),
    SubFrom(i64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cond {
    Gt(i64),
    Lt(i64),
}

impl Cond {
    fn fulfills(&self, acc: i64) -> bool {
        match *self {
            Cond::Gt(v) => acc > v,
            Cond::Lt(v) => acc < v,
        }
    }
}

type Input = Vec<Instruction>;

#[aoc_generator(day11)]
fn parse(input: &str) -> Input {
    input
        .lines()
        .map(|line| {
            let calc = line.strip_prefix("acc = ").unwrap();

            let mut split = calc.split(" if ");
            let operand = split.next().unwrap();
            let condition = split.next();

            let operand = if let Some(rest) = operand.strip_prefix("acc + ") {
                Op::Add(rest.parse().unwrap())
            } else {
                let rest = operand.strip_suffix(" - acc").unwrap();
                Op::SubFrom(rest.parse().unwrap())
            };

            let condition = condition.map(|s| {
                if let Some([_, v]) = s.split(" > ").collect_array() {
                    Cond::Gt(v.parse().unwrap())
                } else if let Some([_, v]) = s.split(" < ").collect_array() {
                    Cond::Lt(v.parse().unwrap())
                } else {
                    unreachable!()
                }
            });

            Instruction { operand, condition }
        })
        .collect()
}

#[aoc(day11, part1)]
fn part1(input: &Input) -> String {
    let pi = run(input, 2026);

    format!("{pi}")
}

fn run(input: &[Instruction], start: i64) -> i64 {
    let mut acc = start;

    for Instruction { operand, condition } in input {
        let cond = condition.map(|c| c.fulfills(acc)).unwrap_or(true);

        if cond {
            acc = match operand {
                Op::Add(v) => acc + v,
                Op::SubFrom(v) => v - acc,
            }
        }
    }

    acc
}

#[aoc(day11, part2)]
fn part2(input: &Input) -> String {
    const GOAL: i64 = 2026;

    // Assume all valid solutions are in this range
    let lookup = execute_symbolically(input, (i64::MIN / 2)..=(i64::MAX / 2));

    let count = lookup
        .iter()
        .filter_map(|(r, c)| r.contains(&GOAL).then_some(*c))
        .sum::<usize>();

    format!("{count}")
}

fn total_weight(ranges: &[(ValRange, usize)]) -> usize {
    ranges
        .iter()
        .map(|(r, count)| (*r.end() as i128 - *r.start() as i128 + 1) as usize * count)
        .sum()
}

type ValRange = RangeInclusive<i64>;

fn execute_symbolically(input: &[Instruction], input_range: ValRange) -> Vec<(ValRange, usize)> {
    let mut ranges = vec![(input_range, 1)];

    let starting_weight = total_weight(&ranges);

    for &instruction in input {
        let old_len = ranges.len();
        let new_ranges = ranges
            .into_iter()
            .flat_map(|(range, count)| {
                symbolic_execution(instruction, range)
                    .into_iter()
                    .map(move |(range, new_count)| (range, new_count * count))
            })
            .collect();
        ranges = new_ranges;
        assert!(!ranges.is_empty());
        assert!(ranges.len() >= old_len);
        assert_eq!(starting_weight, total_weight(&ranges));

        ranges = ranges
            .into_iter()
            .fold(HashMap::new(), |mut acc, (r, c)| {
                *acc.entry(r).or_default() += c;
                acc
            })
            .into_iter()
            .collect();
        assert_eq!(starting_weight, total_weight(&ranges));
    }

    ranges
}

fn symbolic_execution(instruction: Instruction, input_range: ValRange) -> Vec<(ValRange, usize)> {
    assert!(!input_range.is_empty());
    let keep_range: Option<ValRange> = instruction.condition.map(|c| match c {
        Cond::Gt(x) => *input_range.start()..=min(*input_range.end(), x),
        Cond::Lt(x) => max(x, *input_range.start())..=*input_range.end(),
    });

    let execute_input_range = instruction
        .condition
        .map(|c| match c {
            Cond::Gt(x) => max(x + 1, *input_range.start())..=*input_range.end(),
            Cond::Lt(x) => *input_range.start()..=min(*input_range.end(), x - 1),
        })
        .unwrap_or(input_range);

    let execute_output_range = if execute_input_range.is_empty() {
        1..=0
    } else {
        match instruction.operand {
            Op::Add(x) => (*execute_input_range.start() + x)..=(*execute_input_range.end() + x),
            Op::SubFrom(x) => {
                (-*execute_input_range.end() + x)..=(-*execute_input_range.start() + x)
            }
        }
    };

    if let Some(keep_range) = keep_range {
        assert!(!execute_output_range.is_empty() || !keep_range.is_empty());
        vec![(keep_range, 1), (execute_output_range, 1)]
            .into_iter()
            .filter(|(r, _)| !r.is_empty())
            .collect()
    } else {
        assert!(!execute_output_range.is_empty());
        vec![(execute_output_range, 1)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../example/day11.txt");

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), "3545");
    }

    #[test]
    fn part2_example() {
        // assert_eq!(part2(&parse(EXAMPLE)), "40");
        part2(&parse(EXAMPLE));
    }
}
