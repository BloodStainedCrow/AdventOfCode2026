use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

type Input = Vec<Color>;

#[aoc_generator(day2)]
fn parse(input: &str) -> Input {
    input
        .chars()
        .map(|c| match c {
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,

            _ => unreachable!(),
        })
        .collect()
}

fn steps(current: Color, next: Color) -> u8 {
    let steps = ((next as u8 + 6) - (current as u8)) % 6;
    if steps != 0 { steps } else { 6 }
}

#[aoc(day2, part1)]
fn part1(input: &Input) -> String {
    let mut sum = 0;
    let mut current = Color::Red;

    for &next_color in input {
        let steps = steps(current, next_color);

        sum += steps as u32;
        current = next_color;
    }

    format!("{sum}")
}

#[aoc(day2, part2)]
fn part2(input: &Input) -> String {
    let mut sum = 0;
    let mut current = Color::Red;
    let mut counts = input.into_iter().copied().counts();

    while let Some((&next_color, _count)) = counts
        .iter()
        .filter(|(_k, v)| **v > 0)
        .max_by_key(|(k, _v)| steps(current, **k))
    {
        sum += steps(current, next_color) as usize;
        current = next_color;
        *counts.get_mut(&next_color).unwrap() -= 1;
    }

    format!("{sum}")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_1: &str = include_str!("../example/day2_part1.txt");
    const EXAMPLE_2: &str = include_str!("../example/day2_part2.txt");

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE_1)), "16");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE_2)), "32");
    }
}
