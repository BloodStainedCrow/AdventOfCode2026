use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;

struct PasswordDesc {
    seed: String,
    start: usize,
    length: usize,
}

type Input = PasswordDesc;

#[aoc_generator(day8)]
fn parse(input: &str) -> Input {
    let [seed, start, len] = input.lines().collect_array().unwrap();

    let [_, seed] = seed.split_whitespace().collect_array().unwrap();
    let [_, _, start] = start.split_whitespace().collect_array().unwrap();
    let [_, _, length] = len.split_whitespace().collect_array().unwrap();

    PasswordDesc {
        seed: seed.to_string(),
        start: start.parse().unwrap(),
        length: length.parse().unwrap(),
    }
}

#[aoc(day8, part1)]
fn part1(input: &Input) -> String {
    let pw = create_password(input);

    let pw_smart = create_password_smart(input);

    assert_eq!(pw, pw_smart);

    format!("{}", pw)
}

fn create_password(input: &Input) -> String {
    let mut extended = input.seed.clone();

    let mut n = 1;
    loop {
        if extended.chars().count() >= input.start + input.length {
            let pw = extended
                .chars()
                .skip(input.start - 1)
                .take(input.length)
                .collect();

            return pw;
        }

        let extension = extended.chars().skip(n - 1).take(n).collect_vec();

        extended.extend(extension.into_iter().rev());

        n += 1;
    }
}

#[aoc(day8, part2)]
fn part2(input: &Input) -> String {
    let pw = create_password_smart(&PasswordDesc {
        seed: input.seed.clone(),
        start: input.start + 100_000_000_000_000,
        length: input.length,
    });

    format!("{}", pw)
}

fn create_password_smart(input: &Input) -> String {
    (input.start..(input.start + input.length))
        .map(|i| get_char_for_index(input, i))
        .collect()
}

fn get_char_for_index(input: &Input, mut i: usize) -> char {
    let seed_len = input.seed.chars().count();

    while i > seed_len {
        i = get_spot_copied_from(seed_len, i);
    }

    input.seed.chars().nth(i - 1).unwrap()
}

fn get_spot_copied_from(seed_len: usize, i: usize) -> usize {
    assert!(i > seed_len);
    let (prev_len, added) = get_length_added_for_spot(seed_len, i);

    assert!(prev_len + added >= i);
    assert!(prev_len < i);

    let past_prev = i - prev_len;

    assert!(past_prev <= added, "{past_prev}, {added}");

    (added - 1) + added - past_prev + 1
}

fn get_length_added_for_spot(seed_len: usize, i: usize) -> (usize, usize) {
    assert!(i >= seed_len);

    let needed = i - seed_len;

    let disc = 8 * (needed as u128) - 1;
    let prev_steps = ((disc.isqrt() - 1) / 2) as usize;

    let prev_len = seed_len + prev_steps * (prev_steps + 1) / 2;
    let added = prev_steps + 1;

    (prev_len, added)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../example/day8.txt");

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), "dceacbed");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), "edebcaac");
    }

    #[test]
    fn copied_from() {
        assert_eq!(get_spot_copied_from(5, 6), 1);
        assert_eq!(get_spot_copied_from(5, 7), 3);
    }
}
