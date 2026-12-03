use std::cmp::min;

use aoc_runner_derive::{aoc, aoc_generator};

type Input = Vec<Vec<bool>>;

#[aoc_generator(day3)]
fn parse(input: &str) -> Input {
    input
        .lines()
        .map(|line| line.chars().map(|c| c == '#').collect())
        .collect()
}

#[aoc(day3, part1)]
fn part1(grid: &Input) -> String {
    let mut res = 0;

    let height = grid.len();
    let width = grid[0].len();
    for row_idx in 0..height {
        for column_idx in 0..width {
            let max_size = min(width - column_idx, height - row_idx);
            for size in 1..max_size {
                if check_for_distance(grid, (column_idx, row_idx), size) {
                    res += 1;
                }
            }
        }
    }

    format!("{res}")
}

fn check_for_distance(grid: &Input, (column, row): (usize, usize), size: usize) -> bool {
    grid[row][column]
        && grid[row + size][column]
        && grid[row][column + size]
        && grid[row + size][column + size]
}

#[aoc(day3, part2)]
fn part2(grid: &Input) -> String {
    let mut res = 0;

    let height = grid.len();
    let width = grid[0].len();
    // Ew
    for row_idx in 0..height {
        for column_idx in 0..width {
            for x_offs in 0..((width - column_idx) as isize) {
                for y_offs in 0..((height - row_idx) as isize) {
                    if x_offs == 0 && y_offs == 0 {
                        continue;
                    }

                    if check_for_offset(grid, (column_idx, row_idx), (x_offs, y_offs))
                        .unwrap_or(false)
                    {
                        res += 1;
                    }
                }
            }
        }
    }

    format!("{res}")
}

fn check_for_offset(
    grid: &Input,
    (column, row): (usize, usize),
    (x_offs, y_offs): (isize, isize),
) -> Option<bool> {
    let a = [row, column];
    let b = [
        row.checked_add_signed(y_offs)?,
        column.checked_add_signed(x_offs)?,
    ];
    let c = [
        row.checked_add_signed(x_offs)?,
        column.checked_add_signed(-y_offs)?,
    ];
    let d = [
        row.checked_add_signed(y_offs)?.checked_add_signed(x_offs)?,
        column
            .checked_add_signed(x_offs)?
            .checked_add_signed(-y_offs)?,
    ];

    if a > b || a > c || a > d {
        // Dedup
        return None;
    }

    Some(
        *grid.get(a[0])?.get(a[1])?
            && *grid.get(b[0])?.get(b[1])?
            && *grid.get(c[0])?.get(c[1])?
            && *grid.get(d[0])?.get(d[1])?,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_1: &str = include_str!("../example/day3_part1.txt");
    const EXAMPLE_2: &str = include_str!("../example/day3_part2.txt");

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE_1)), "30");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE_2)), "196");
    }
}
