use std::iter;

use aoc_runner_derive::{aoc, aoc_generator};
use indicatif::ParallelProgressIterator;
use itertools::Itertools;
use ordered_float::OrderedFloat;
use pathfinding::directed::bfs::bfs_reach;
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};

type Grid = Vec<Vec<char>>;
type Input = Vec<Grid>;

#[aoc_generator(day10)]
fn parse(input: &str) -> Input {
    input
        .split("\n\n")
        .map(|grid| grid.lines().map(|line| line.chars().collect()).collect())
        .collect()
}

#[aoc(day10, part1)]
fn part1(input: &Input) -> String {
    let res: usize = input.par_iter().map(|grid| part_1_impl(&grid)).product();

    format!("{res}")
}

fn get(grid: &Grid, pos: (usize, usize)) -> Option<char> {
    grid.get(pos.1)?.get(pos.0).copied()
}

const NEIGHBOR_OFFS: [(isize, isize); 4] = [(0, 1), (0, -1), (1, 0), (-1, 0)];

fn sub_grids(grid: &Grid) -> impl Iterator<Item = Grid> {
    let mut ret = vec![];
    let mut last_split = 0;
    for x in 0..grid[0].len() {
        if grid.iter().all(|line| line[x] == '#') {
            ret.push(
                grid.iter()
                    .map(|line| line[last_split..=x].to_vec())
                    .collect(),
            );
            last_split = x;
        }
    }

    ret.into_iter()
}

fn part_1_impl(grid: &Grid) -> usize {
    let steps: usize = sub_grids(grid)
        .map(|grid| {
            let starts = grid
                .iter()
                .enumerate()
                .flat_map(|(y, line)| line.iter().positions(|c| *c == '@').zip(iter::repeat(y)))
                .collect_vec();

            steps_needed(starts, &grid)
        })
        .sum();

    steps
}

fn steps_needed(starts: Vec<(usize, usize)>, grid: &Grid) -> usize {
    let goals_for_start: Vec<_> = starts
        .iter()
        .map(|start| {
            bfs_reach(*start, |&(x, y)| {
                NEIGHBOR_OFFS
                    .into_iter()
                    .map(move |offs| (x.wrapping_add_signed(offs.0), y.wrapping_add_signed(offs.1)))
                    .filter(|&neighbor_pos| {
                        get(grid, neighbor_pos).is_some() && get(grid, neighbor_pos) != Some('#')
                    })
            })
            .filter(|pos| get(grid, *pos) == Some('S'))
            .collect_vec()
        })
        .collect();

    let res = pathfinding::directed::astar::astar(
        &starts,
        |positions| {
            (0..positions.len())
                .cartesian_product(NEIGHBOR_OFFS)
                .map(|(robot, offs)| {
                    let mut next = positions.clone();
                    next[robot] = (
                        next[robot].0.wrapping_add_signed(offs.0),
                        next[robot].1.wrapping_add_signed(offs.1),
                    );
                    next
                })
                .filter(|positions| positions.iter().all_unique())
                .filter(|positions| {
                    positions
                        .iter()
                        .all(|&pos| get(grid, pos).is_some() && get(grid, pos) != Some('#'))
                })
                .map(|node| (node, 1.0.into()))
                .collect_vec()
        },
        |pos| {
            pos.iter()
                .zip(&goals_for_start)
                .map(|(pos, goals)| {
                    goals
                        .iter()
                        .map(|goal| distance(*goal, *pos))
                        .min()
                        .unwrap()
                })
                .sum::<OrderedFloat<f64>>()
        },
        |positions| positions.iter().all(|pos| get(grid, *pos) == Some('S')),
    )
    .unwrap();

    res.0.len() - 1
}

fn distance(a: (usize, usize), b: (usize, usize)) -> OrderedFloat<f64> {
    let x = a.0 as f64 - b.0 as f64;
    let y = a.1 as f64 - b.1 as f64;

    (x * x + y * y).sqrt().into()
}

#[aoc(day10, part2)]
fn part2(input: &Input) -> String {
    let res: usize = input
        .par_iter()
        .map(|grid| part_2_impl(&grid))
        .progress()
        .product();

    format!("{res}")
}

fn part_2_impl(grid: &Grid) -> usize {
    let starts = grid
        .iter()
        .enumerate()
        .flat_map(|(y, line)| line.iter().positions(|c| *c == '@').zip(iter::repeat(y)))
        .collect_vec();

    let steps = steps_needed_all_same(starts, &grid);

    steps
}

fn steps_needed_all_same(starts: Vec<(usize, usize)>, grid: &Grid) -> usize {
    let goals_for_start: Vec<_> = starts
        .iter()
        .map(|start| {
            bfs_reach(*start, |&(x, y)| {
                NEIGHBOR_OFFS
                    .into_iter()
                    .map(move |offs| (x.wrapping_add_signed(offs.0), y.wrapping_add_signed(offs.1)))
                    .filter(|&neighbor_pos| {
                        get(grid, neighbor_pos).is_some() && get(grid, neighbor_pos) != Some('#')
                    })
            })
            .filter(|pos| get(grid, *pos) == Some('S'))
            .collect_vec()
        })
        .collect();

    let res = pathfinding::directed::astar::astar(
        &starts,
        |positions| {
            NEIGHBOR_OFFS
                .into_iter()
                .map(|offs| {
                    (
                        positions
                            .clone()
                            .into_iter()
                            .map(move |pos| {
                                let new_pos = (
                                    pos.0.wrapping_add_signed(offs.0),
                                    pos.1.wrapping_add_signed(offs.1),
                                );

                                if get(grid, new_pos).unwrap_or('#') != '#' {
                                    new_pos
                                } else {
                                    pos
                                }
                            })
                            .collect(),
                        1.0.into(),
                    )
                })
                .collect_vec()
        },
        |pos| {
            pos.iter()
                .zip(&goals_for_start)
                .map(|(pos, goals)| {
                    goals
                        .iter()
                        .map(|goal| distance(*goal, *pos))
                        .min()
                        .unwrap()
                })
                .max()
                .unwrap()
        },
        |positions| positions.iter().all(|pos| get(grid, *pos) == Some('S')),
    )
    .unwrap();

    res.0.len() - 1
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../example/day10.txt");

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), "48384");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), "11424");
    }
}
