use std::collections::HashSet;

use aoc_runner_derive::{aoc, aoc_generator};

type Input = Vec<Button>;

#[derive(Debug, Clone)]
enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(String, String),
    Octal,
    Backspace,
}

impl Button {
    fn apply(&self, value: u64) -> u64 {
        match self {
            Button::Append(v) => {
                assert!(*v < 10);
                value * 10 + v
            }
            Button::Multiply(v) => value * v,
            Button::Divide(v) => value / v,
            Button::Replace(old, new) => {
                let val_str = format!("{value}");
                let replaced = val_str.replace(old, &new);
                replaced.parse().unwrap()
            }
            Button::Octal => {
                let val_str = format!("{value:o}");
                val_str.parse().unwrap()
            }
            Button::Backspace => value / 10,
        }
    }
}

fn b2i(b: &u8) -> u64 {
    char::from(*b).to_digit(10).unwrap() as _
}

#[aoc_generator(day5)]
fn parse(input: &str) -> Input {
    input
        .split_whitespace()
        .map(|stuff| stuff.strip_prefix('[').unwrap().strip_suffix(']').unwrap())
        .map(|content| match content.as_bytes() {
            b"oct" => Button::Octal,
            b"bksp" => Button::Backspace,
            [b'*', v] => Button::Multiply(b2i(v)),
            [b'/', v] => Button::Divide(b2i(v)),
            [old, b'-', b'>', new] => {
                Button::Replace(format!("{}", b2i(old) as u8), format!("{}", b2i(new) as u8))
            }
            [a] => Button::Append(b2i(a)),

            _ => unreachable!("{content}"),
        })
        .collect()
}

#[aoc(day5, part1)]
fn part1(input: &Input) -> String {
    let mut dedup = HashSet::new();
    options_part_1(0, input, &mut dedup, 3);

    let options: HashSet<u64> = dedup.into_iter().map(|(val, _)| val).collect();
    let sum: u64 = options.into_iter().sum();

    format!("{sum}")
}

fn options_part_1(
    start_val: u64,
    buttons: &[Button],
    dedup: &mut HashSet<(u64, usize)>,
    depth: usize,
) {
    if dedup.contains(&(start_val, depth)) {
        return;
    }
    dedup.insert((start_val, depth));

    if depth == 0 {
        return;
    }

    buttons
        .iter()
        .for_each(|btn| options_part_1(btn.apply(start_val), buttons, dedup, depth - 1));
}

#[aoc(day5, part2)]
fn part2(input: &Input) -> String {
    let mut options = HashSet::new();
    options_part_2(0, input, &mut options);

    let sum: u64 = options.into_iter().sum();

    format!("{sum}")
}

fn options_part_2(start_val: u64, buttons: &[Button], dedup: &mut HashSet<u64>) {
    if dedup.contains(&start_val) {
        return;
    }
    dedup.insert(start_val);

    buttons.iter().for_each(|btn| {
        let mut new_value = btn.apply(start_val);
        if new_value > 9999 {
            new_value = start_val;
        }
        options_part_2(new_value, buttons, dedup)
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../example/day5.txt");

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), "4268");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), "35332647");
    }
}
