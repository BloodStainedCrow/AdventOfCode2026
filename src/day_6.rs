use std::{collections::HashMap, fs::File, io::Write, iter, path::PathBuf};

use aoc_runner_derive::{aoc, aoc_generator};
use itertools::{Either, Itertools};
use pathfinding::directed::bfs::bfs;

type Input = Vec<(u32, u32)>;

#[aoc_generator(day6)]
fn parse(input: &str) -> Input {
    input
        .lines()
        .flat_map(|line| {
            let (left, right) = line.split('-').collect_tuple().unwrap();
            let left = left.parse().unwrap();

            iter::repeat(left).zip(right.split(',').map(|right| right.parse().unwrap()))
        })
        .collect()
}

#[aoc(day6, part1)]
fn part1(rules: &Input) -> String {
    let connections: HashMap<u32, Vec<u32>> = rules
        .iter()
        .copied()
        .chain(rules.iter().map(|(a, b)| (*b, *a)))
        .into_group_map();

    let center = find_center(&connections);

    format!("{}", center)
}

fn find_center(connections: &HashMap<u32, Vec<u32>>) -> u32 {
    let corners = connections
        .iter()
        .filter(|(_k, v)| v.len() == 2)
        .collect_vec();

    let area = connections.len();
    let width = area.isqrt();
    let distance_to_center = width - 1;

    let (center, _) = corners
        .iter()
        .flat_map(|(id, _)| reachable_in_steps(**id, connections, distance_to_center))
        .counts()
        .into_iter()
        .filter(|(_id, count)| *count == 4)
        .exactly_one()
        .unwrap();

    center
}

fn reachable_in_steps(
    start: u32,
    connections: &HashMap<u32, Vec<u32>>,
    distance: usize,
) -> impl Iterator<Item = u32> {
    let paths = pathfinding::directed::dijkstra::dijkstra_all(&start, |id| {
        connections[id].iter().copied().zip(iter::repeat(1usize))
    });

    paths
        .into_iter()
        .filter_map(move |(k, (_node, cost))| (cost == distance).then_some(k))
}

#[aoc(day6, part2)]
fn part2(rules: &Input) -> String {
    let pos = part2_impl(rules, [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))], 2026);

    format!("{:?}", pos)
}

fn part2_impl(rules: &Input, starts: [(u32, (usize, usize)); 3], goal: u32) -> (usize, usize) {
    let connections: HashMap<u32, Vec<u32>> = rules
        .iter()
        .copied()
        .chain(rules.iter().map(|(a, b)| (*b, *a)))
        .into_group_map();
    let area = connections.len();
    let width = area.isqrt();

    let corners = connections
        .iter()
        .filter(|(_k, v)| v.len() == 2)
        .collect_vec();

    let ids_to_positions = starts;
    let corners_position_options =
        corners
            .into_iter()
            .sorted_by_key(|(k, _v)| **k)
            .filter_map(|(corner_id, _)| {
                Some((
                    *corner_id,
                    match find_pos(*corner_id, &connections, width, &ids_to_positions) {
                        Ok(v) => vec![v],
                        Err(v) => {
                            assert!(!v.is_empty());
                            v
                        }
                    },
                ))
            });

    let corner_positions = find_square(corners_position_options.collect_vec(), width);

    let ids_to_positions = starts.into_iter().chain(corner_positions).collect_vec();

    let positions = ids_to_positions.clone().into_iter().flat_map(|(id, pos)| {
        let distance_to_goal = bfs(&id, |id| connections[id].iter().copied(), |id| *id == goal)
            .unwrap()
            .len()
            - 1;

        positions_reachable_in_steps(pos, distance_to_goal, width)
    });

    visualize(positions.collect_vec(), &ids_to_positions);

    let pos = find_pos(goal, &connections, width, &ids_to_positions);

    pos.unwrap()
}

fn find_square(
    corners_position_options: Vec<(u32, Vec<(usize, usize)>)>,
    width: usize,
) -> [(u32, (usize, usize)); 4] {
    let per_id = corners_position_options;

    assert!(per_id.iter().all(|(_, v)| !v.is_empty()), "{:?}", per_id);

    for v in per_id
        .iter()
        .map(|(k, v)| iter::repeat(*k).zip(v.iter().copied()))
        .multi_cartesian_product()
    {
        for perm in v.iter().copied().permutations(4) {
            let [
                a @ (_, a_pos),
                b @ (_, b_pos),
                c @ (_, c_pos),
                d @ (_, d_pos),
            ] = &*perm
            else {
                unreachable!("Not four corners")
            };

            if is_orth_and_dist(*a_pos, *b_pos, width - 1)
                && is_orth_and_dist(*a_pos, *c_pos, width - 1)
                && is_orth_and_dist(*c_pos, *d_pos, width - 1)
                && is_orth_and_dist(*b_pos, *d_pos, width - 1)
            {
                return [*a, *b, *c, *d];
            }
        }
    }

    unreachable!("Could not find square")
}

fn is_orth_and_dist(a: (usize, usize), b: (usize, usize), dist: usize) -> bool {
    (a.0.abs_diff(b.0) == dist && a.1 == b.1) || (a.0 == b.0 && a.1.abs_diff(b.1) == dist)
}

fn find_pos(
    goal: u32,
    connections: &HashMap<u32, Vec<u32>>,
    width: usize,
    ids_to_positions: &[(u32, (usize, usize))],
) -> Result<(usize, usize), Vec<(usize, usize)>> {
    ids_to_positions
        .into_iter()
        .copied()
        .flat_map(|(start, pos)| {
            let distance_to_goal = bfs(&start, |id| connections[id].iter().copied(), |id| *id == goal)
                .unwrap()
                .len()
                - 1;

                if goal == 7 {
                    let pos_options = positions_reachable_in_steps(pos, distance_to_goal, width).collect_vec();
                    assert!(pos_options.contains(&(12, 22)), "start:{start}, start_pos:{pos:?}, distance:{distance_to_goal}, positions:{pos_options:?}");
                }

            positions_reachable_in_steps(pos, distance_to_goal, width)
        })
        .counts()
        .into_iter()
        .filter_map(|(pos, count)| (count == ids_to_positions.len()).then_some(pos))
        .exactly_one()
        .map_err(|e| e.collect_vec())
}

fn visualize(positions: Vec<(usize, usize)>, starts: &[(u32, (usize, usize))]) {
    let width = positions.iter().map(|(x, _y)| x).max().copied().unwrap() + 1;
    let height = positions.iter().map(|(_x, y)| y).max().copied().unwrap() + 1;

    let mut data = vec![vec!['.'; width]; height];

    for (_id, pos) in starts {
        data[pos.1][pos.0] = 'C';
    }

    for (x, y) in positions {
        if data[y][x] == '.' {
            data[y][x] = '1'
        } else if let Some(digit) = data[y][x].to_digit(10) {
            data[y][x] = char::from_digit(digit + 1, 10).unwrap();
        }
    }

    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("visualizations/day6.txt");
    let mut file = File::create(path).unwrap();

    for line in data {
        for dot in line {
            write!(file, "{dot}").unwrap();
        }
        writeln!(file).unwrap();
    }
}

fn positions_reachable_in_steps(
    start: (usize, usize),
    distance: usize,
    width: usize,
) -> impl Iterator<Item = (usize, usize)> {
    if distance == 0 {
        return Either::Left(iter::once(start));
    }

    let x = (start.0.saturating_sub(distance))..=(start.0 + distance);
    let pos = x
        .flat_map(move |x| {
            let used_dist = x.abs_diff(start.0);
            let remaining = distance - used_dist;
            [
                (x, start.1 + remaining),
                (x, start.1.wrapping_sub(remaining)),
            ]
        })
        .dedup()
        .filter(move |(x, y)| *x <= start.0 + width && *y <= start.1 + width)
        .filter(move |(x, y)| start.0.abs_diff(*x) + start.1.abs_diff(*y) == distance);

    Either::Right(pos)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../example/day6.txt");

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), "6");
    }

    #[test]
    fn part2_example() {
        let pos = part2_impl(
            &parse(EXAMPLE),
            [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))],
            7,
        );
        assert_eq!(pos, (12, 22));
    }
}
