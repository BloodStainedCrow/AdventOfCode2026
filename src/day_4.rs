use aoc_runner_derive::{aoc, aoc_generator};

type Input = Vec<Vec<Option<char>>>;

#[aoc_generator(day4)]
fn parse(input: &str) -> Input {
    input
        .lines()
        .map(|line| line.chars().map(|c| (c != '?').then_some(c)).collect())
        .collect()
}

#[aoc(day4, part1)]
fn part1(input: &Input) -> String {
    let mut sum = 0;

    'next_code: for barcode in input {
        for len in 1..=barcode.len() {
            if check_len(barcode, len) {
                sum += len;
                continue 'next_code;
            }
        }
        unreachable!()
    }

    format!("{sum}")
}

fn check_len(barcode: &[Option<char>], len: usize) -> bool {
    for start_pos in 0..len {
        let mut pos = start_pos + len;
        let mut output = barcode[start_pos];
        while pos < barcode.len() {
            let found = &barcode[pos];
            match (output, found) {
                (None, None) => {}
                (None, Some(c)) => {
                    output = Some(*c);
                }
                (Some(_), None) => {}
                (Some(o), Some(f)) => {
                    if o != *f {
                        return false;
                    }
                }
            }

            pos += len;
        }
    }

    true
}

#[aoc(day4, part2)]
fn part2(input: &Input) -> String {
    let real_barcode: Vec<Option<char>> = input.into_iter().flatten().cloned().collect();

    for len in 1..=real_barcode.len() {
        if check_len(&real_barcode, len) {
            return format!("{len}");
        }
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_1: &str = include_str!("../example/day4_part1.txt");
    const EXAMPLE_2: &str = include_str!("../example/day4_part2.txt");

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE_1)), "16");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE_2)), "16");
    }
}
