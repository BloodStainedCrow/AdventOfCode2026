use std::{
    borrow::Cow,
    collections::{HashMap, HashSet},
};

use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;

#[derive(Debug, Clone, Copy)]
struct Instruction {
    operand: Op,
    condition: Option<Cond>,
}

#[derive(Debug, Clone, Copy)]
enum Op {
    Add(i64),
    SubFrom(i64),
}

#[derive(Debug, Clone, Copy)]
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

fn run(input: &Input, goal: i64) -> i64 {
    let mut acc = goal;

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
    // let mut dedup = HashMap::new();

    let count = options_count_only(input, 2026);
    // let count = options.len();

    format!("{count}")
}

fn options(
    input: &[Instruction],
    goal: i64,
    dedup: &mut HashMap<i64, HashSet<i64>>,
) -> HashSet<i64> {
    if let Some(cached) = dedup.get(&goal) {
        dbg!(input.len());
        return cached.clone();
    }

    let Some(last) = input.last() else {
        return vec![goal].into_iter().collect();
    };

    let mut needed: Vec<i64> = vec![];

    if let Some(cond) = last.condition {
        if !cond.fulfills(goal) {
            needed.push(goal);
        }
    }

    let rev = match last.operand {
        Op::Add(v) => goal - v,
        Op::SubFrom(v) => v - goal,
    };

    if last.condition.map(|c| c.fulfills(rev)).unwrap_or(true) {
        needed.push(rev);
    }

    let len = input.len();
    let options: HashSet<i64> = needed
        .into_iter()
        .flat_map(|needed| options(&input[..(len - 1)], needed, dedup))
        .collect();

    options
}

fn options_count_only(input: &[Instruction], goal: i64) -> usize {
    let Some(last) = input.last() else {
        return 1;
    };

    let mut needed: Vec<i64> = vec![];

    if let Some(cond) = last.condition {
        if !cond.fulfills(goal) {
            needed.push(goal);
        }
    }

    let rev = match last.operand {
        Op::Add(v) => goal - v,
        Op::SubFrom(v) => v - goal,
    };

    if last.condition.map(|c| c.fulfills(rev)).unwrap_or(true) {
        needed.push(rev);
    }

    let len = input.len();
    let options = needed
        .into_iter()
        .map(|needed| options_count_only(&input[..(len - 1)], needed))
        .sum();

    if input.len() > 80 {
        dbg!(options);
    }

    options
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
        assert_eq!(part2(&parse(EXAMPLE)), "40");
    }
}
