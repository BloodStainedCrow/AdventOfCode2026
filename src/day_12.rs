use std::collections::HashMap;
use std::iter;

use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;
use pathfinding::directed::dijkstra::{dijkstra, dijkstra_all};
use strum::{EnumIter, IntoEnumIterator};

type Input = HashMap<char, Room>;

#[derive(Debug)]
struct Room {
    // True if the tile is walkable
    mundane: Vec<Vec<bool>>,

    recursive: Vec<Vec<char>>,
}

#[aoc_generator(day12)]
fn parse(input: &str) -> Input {
    input
        .split("\n\n\n")
        .map(|room_str| {
            let [room_line, recursive, mundane] = room_str.split("\n\n").collect_array().unwrap();

            let [_, name, _] = room_line.split('"').collect_array().unwrap();
            let name = name.chars().exactly_one().unwrap();

            let recursive = recursive
                .lines()
                .map(|line| line.chars().collect())
                .collect();
            let mundane = mundane
                .lines()
                .map(|line| line.chars().map(|c| c == '.').collect())
                .collect();

            (name, Room { mundane, recursive })
        })
        .collect()
}

#[aoc(day12, part1)]
fn part1(input: &Input) -> String {
    let room_size = input[&'T'].recursive.len();
    let mundane = get_mundane_connections(input);
    let mut rec = get_recursive_connections(input, mundane);

    for _ in 0..7 {
        rec = get_recursive_connections(input, rec);
    }

    let room = &input[&'T'];

    let v = (0..room_size).map(|y| ((0usize, y), Side::Left));
    let distance = v
        .filter_map(|start| {
            dijkstra(
                &start,
                |((x, y), start_side)| {
                    let neighbor_offs = start_side.into_offset();
                    let neighbor_pos = (
                        x.wrapping_add_signed(neighbor_offs.0),
                        y.wrapping_add_signed(neighbor_offs.1),
                    );
                    let neighbor = get(&room.recursive, neighbor_pos);

                    neighbor
                        .into_iter()
                        .map(|_| ((neighbor_pos, start_side.rev()), 1))
                        .chain(
                            Side::iter()
                                .filter(|dest_side| dest_side != start_side)
                                .filter_map(|dest_side| {
                                    let current_tile = get(&room.recursive, (*x, *y)).unwrap();

                                    Some((
                                        ((*x, *y), dest_side),
                                        *rec.get(current_tile)?.get(&(*start_side, dest_side))?,
                                    ))
                                }),
                        )
                        .collect_vec()
                },
                |(p, s)| p.0 == room_size - 1 && *s == Side::Right,
            )
        })
        .max_by_key(|v| v.1)
        .unwrap();

    format!("{}", distance.1)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, EnumIter)]
enum Side {
    Top,
    Left,
    Right,
    Bottom,
}

impl Side {
    fn into_offset(self) -> (isize, isize) {
        match self {
            Side::Top => (0, -1),
            Side::Left => (-1, 0),
            Side::Bottom => (0, 1),
            Side::Right => (1, 0),
        }
    }

    fn rev(self) -> Self {
        match self {
            Side::Top => Self::Bottom,
            Side::Left => Self::Right,
            Side::Right => Self::Left,
            Side::Bottom => Self::Top,
        }
    }
}

fn get_recursive_connections(
    input: &Input,
    prev: HashMap<char, HashMap<(Side, Side), usize>>,
) -> HashMap<char, HashMap<(Side, Side), usize>> {
    input
        .iter()
        .map(|(name, room)| (*name, get_recursive_connections_for_room(room, &prev)))
        .collect()
}

fn get<T>(data: &[Vec<T>], pos: (usize, usize)) -> Option<&T> {
    data.get(pos.1)?.get(pos.0)
}

fn get_recursive_connections_for_room(
    room: &Room,
    prev: &HashMap<char, HashMap<(Side, Side), usize>>,
) -> HashMap<(Side, Side), usize> {
    let room_size = room.recursive.len();
    Side::iter()
        .flat_map(|start| {
            let start_pos = match start {
                Side::Top => (room_size / 2, 0),
                Side::Left => (0, room_size / 2),
                Side::Bottom => (room_size / 2, room_size - 1),
                Side::Right => (room_size - 1, room_size / 2),
            };

            let costs = dijkstra_all(&(start_pos, start), |((x, y), start_side)| {
                let neighbor_offs = start_side.into_offset();
                let neighbor_pos = (
                    x.wrapping_add_signed(neighbor_offs.0),
                    y.wrapping_add_signed(neighbor_offs.1),
                );
                let neighbor = get(&room.recursive, neighbor_pos);

                neighbor
                    .into_iter()
                    .map(|_| ((neighbor_pos, start_side.rev()), 1))
                    .chain(
                        Side::iter()
                            .filter(|dest_side| dest_side != start_side)
                            .filter_map(|dest_side| {
                                let current_tile = get(&room.recursive, (*x, *y)).unwrap();

                                Some((
                                    ((*x, *y), dest_side),
                                    *prev.get(current_tile)?.get(&(*start_side, dest_side))?,
                                ))
                            }),
                    )
                    .collect_vec()
            });

            Side::iter()
                .filter_map(move |end| {
                    let end_pos = match end {
                        Side::Top => (room_size / 2, 0),
                        Side::Left => (0, room_size / 2),
                        Side::Bottom => (room_size / 2, room_size - 1),
                        Side::Right => (room_size - 1, room_size / 2),
                    };

                    costs.get(&(end_pos, end)).map(|(_, cost)| (end, *cost))
                })
                .zip(iter::repeat(start))
                .map(|((end, cost), start)| ((start, end), cost))
        })
        .collect()
}

fn get_mundane_connections(input: &Input) -> HashMap<char, HashMap<(Side, Side), usize>> {
    input
        .iter()
        .map(|(name, room)| (*name, get_mundane_connections_for_room(room)))
        .collect()
}

fn get_mundane_connections_for_room(room: &Room) -> HashMap<(Side, Side), usize> {
    let room_size = room.mundane.len();
    Side::iter()
        .flat_map(|start| {
            let start_pos = match start {
                Side::Top => (room_size / 2, 0),
                Side::Left => (0, room_size / 2),
                Side::Bottom => (room_size / 2, room_size - 1),
                Side::Right => (room_size - 1, room_size / 2),
            };
            assert!(
                room.mundane[start_pos.1][start_pos.0],
                "A room does not have an exit one a side."
            );

            let costs = dijkstra_all(&start_pos, |(x, y)| {
                Side::iter()
                    .map(Side::into_offset)
                    .map(move |offs| (x.wrapping_add_signed(offs.0), y.wrapping_add_signed(offs.1)))
                    .filter(|neighbor| {
                        let Some(line) = room.mundane.get(neighbor.1) else {
                            return false;
                        };

                        let Some(c) = line.get(neighbor.0) else {
                            return false;
                        };

                        *c
                    })
                    .map(|neighbor| (neighbor, 1))
                    .collect_vec()
            });

            Side::iter()
                .filter_map(move |end| {
                    let end_pos = match end {
                        Side::Top => (room_size / 2, 0),
                        Side::Left => (0, room_size / 2),
                        Side::Bottom => (room_size / 2, room_size - 1),
                        Side::Right => (room_size - 1, room_size / 2),
                    };
                    assert!(
                        room.mundane[end_pos.1][end_pos.0],
                        "A room does not have an exit one a side."
                    );

                    costs.get(&end_pos).map(|(_, cost)| (end, *cost))
                })
                .zip(iter::repeat(start))
                .map(|((end, cost), start)| ((start, end), cost))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../example/day12.txt");

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), "19472200");
    }
}
