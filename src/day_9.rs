use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::Write,
    iter,
    path::PathBuf,
};

use aoc_runner_derive::{aoc, aoc_generator};
use indicatif::ParallelProgressIterator;
use itertools::Itertools;
use pathfinding::{
    directed::{bfs::bfs_reach, dfs::dfs},
    undirected::connected_components::{self, connected_components},
};
use petgraph::{
    algo::is_cyclic_undirected, dot::Dot, graph::NodeIndex, stable_graph::StableUnGraph,
};
use rayon::iter::{IntoParallelIterator, ParallelIterator};

type Input = Vec<Vec<char>>;

#[aoc_generator(day9)]
fn parse(input: &str) -> Input {
    input.lines().map(|line| line.chars().collect()).collect()
}

fn get(input: &Input, pos: (usize, usize)) -> Option<char> {
    input.get(pos.1)?.get(pos.0).copied()
}

fn points_into(input: &Input, source: (usize, usize), dest: (usize, usize)) -> Option<bool> {
    assert_eq!(source.0.abs_diff(dest.0) + source.1.abs_diff(dest.1), 1);

    match get(input, source) {
        Some('#') => Some(false),
        Some('|') => Some(source.0 == dest.0),
        Some('-') => Some(source.1 == dest.1),
        Some('F') => Some(
            (source.0 + 1 == dest.0 && source.1 == dest.1)
                || (source.0 == dest.0 && source.1 + 1 == dest.1),
        ),
        Some('7') => Some(
            (source.0.wrapping_sub(1) == dest.0 && source.1 == dest.1)
                || (source.0 == dest.0 && source.1 + 1 == dest.1),
        ),
        Some('L') => Some(
            (source.0 + 1 == dest.0 && source.1 == dest.1)
                || (source.0 == dest.0 && source.1.wrapping_sub(1) == dest.1),
        ),
        Some('J') => Some(
            (source.0.wrapping_sub(1) == dest.0 && source.1 == dest.1)
                || (source.0 == dest.0 && source.1.wrapping_sub(1) == dest.1),
        ),
        Some('.') => None,
        None => Some(false),

        _ => unreachable!(),
    }
}

fn points_into_source_changes(
    option: char,
    source: (usize, usize),
    dest: (usize, usize),
) -> Option<bool> {
    // assert_eq!(source.0.abs_diff(dest.0) + source.1.abs_diff(dest.1), 1);

    match Some(option) {
        Some('#') => Some(false),
        Some('|') => Some(source.0 == dest.0),
        Some('-') => Some(source.1 == dest.1),
        Some('F') => Some(
            (source.0 + 1 == dest.0 && source.1 == dest.1)
                || (source.0 == dest.0 && source.1 + 1 == dest.1),
        ),
        Some('7') => Some(
            (source.0.wrapping_sub(1) == dest.0 && source.1 == dest.1)
                || (source.0 == dest.0 && source.1 + 1 == dest.1),
        ),
        Some('L') => Some(
            (source.0 + 1 == dest.0 && source.1 == dest.1)
                || (source.0 == dest.0 && source.1.wrapping_sub(1) == dest.1),
        ),
        Some('J') => Some(
            (source.0.wrapping_sub(1) == dest.0 && source.1 == dest.1)
                || (source.0 == dest.0 && source.1.wrapping_sub(1) == dest.1),
        ),
        Some('.') => None,
        None => Some(false),

        _ => unreachable!(),
    }
}

const NEIGHBOR_OFFS: [(isize, isize); 4] = [(0, 1), (0, -1), (1, 0), (-1, 0)];

fn lookup(a: usize, b: usize) -> char {
    match (a, b) {
        (0, 1) => '|',
        (2, 3) => '-',
        (0, 2) => 'F',
        (0, 3) => '7',
        (1, 2) => 'L',
        (1, 3) => 'J',

        _ => unreachable!(),
    }
}

fn deduce(input: &Input, pos: (usize, usize)) -> Option<char> {
    let v = get(input, pos);

    if let Some(v) = v
        && v != '.'
    {
        return None;
    }

    let neighbor_data = NEIGHBOR_OFFS
        .into_iter()
        .enumerate()
        .filter_map(|(idx, offs)| {
            Some((
                idx,
                (
                    pos.0.checked_add_signed(offs.0)?,
                    pos.1.checked_add_signed(offs.1)?,
                ),
            ))
        })
        .map(|(offs, source)| (offs, points_into(input, source, pos)))
        .collect_vec();

    if let Some([&a, &b]) = neighbor_data
        .iter()
        .filter_map(|(offs, data)| (*data == Some(true)).then_some(offs))
        .collect_array()
    {
        return Some(lookup(a, b));
    }

    if let Some([&a, &b]) = neighbor_data
        .iter()
        .filter_map(|(offs, data)| (*data != Some(false)).then_some(offs))
        .collect_array()
    {
        return Some(lookup(a, b));
    }

    None
}

fn cost_for_char(c: char) -> usize {
    match c {
        '.' => 0,
        '#' => 0,
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,

        _ => unreachable!(),
    }
}
fn cost(grid: &Vec<Vec<char>>) -> usize {
    grid.into_iter()
        .enumerate()
        .flat_map(|(y, line)| line.into_iter().enumerate().zip(iter::repeat(y)))
        .map(|((x, c), y)| cost_for_char(*c) * (1 + y + x * 1000))
        .sum()
}

#[aoc(day9, part1)]
fn part1(input: &Input) -> String {
    let mut grid = input.clone();

    let mut changed = true;
    while changed {
        changed = false;

        for y in 0..grid.len() {
            for x in 0..grid[y].len() {
                if let Some(deduced) = deduce(&grid, (x, y)) {
                    assert_ne!(grid[y][x], deduced);
                    grid[y][x] = deduced;
                    changed = true;
                }
            }
        }
    }

    visualize(&grid, 1);

    let cost = cost(&grid);

    format!("{cost}")
}

fn visualize(grid: &Vec<Vec<char>>, part: usize) {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join(format!("visualizations/day9_part{}.txt", part));
    let mut file = File::create(path).unwrap();

    for line in grid {
        for dot in line {
            write!(file, "{dot}").unwrap();
        }
        writeln!(file).unwrap();
    }
}

fn visualize_comp(
    grid: &Vec<Vec<char>>,
    pos_to_comp: &HashMap<(usize, usize), ComponentId>,
    part: usize,
) {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join(format!("visualizations/day9_part{}.txt", part));
    let mut file = File::create(path).unwrap();

    for (y, line) in grid.into_iter().enumerate() {
        for (x, dot) in line.into_iter().enumerate() {
            if *dot == '#' || *dot == '.' {
                write!(file, "{dot}").unwrap();
                continue;
            }

            let comp = pos_to_comp.get(&(x, y)).copied();
            let c = comp
                .map(|comp| char::from_digit(comp.0 as u32, 36))
                .flatten()
                .unwrap_or('?');
            write!(file, "{c}").unwrap();
        }
        writeln!(file).unwrap();
    }
}

#[aoc(day9, part2)]
fn part2(input: &Input) -> String {
    let mut input = input.clone();

    let mut changed = true;
    while changed {
        changed = false;

        for y in 0..input.len() {
            for x in 0..input[y].len() {
                if let Some(deduced) = deduce(&input, (x, y)) {
                    assert_ne!(input[y][x], deduced);
                    input[y][x] = deduced;
                    changed = true;
                }
            }
        }
    }

    let pockets = get_pockets(&input);
    let pocket_map = pocket_map(&pockets);

    let components = get_components(&input, &pocket_map);
    let component_map = component_map(&components);
    // visualize_comp(&input, &component_map, 6);

    let options = get_options_per_pocket(&pockets, &input);
    assert_eq!(options.iter().position(|v| Vec::is_empty(v)), None);

    let connections = option_connections(&input, component_map, options.clone());

    let mut graph = Graph::default();

    let mut map = HashMap::new();
    for component in 0..components.len() {
        let node_index = graph.add_node(ComponentId(component));
        map.insert(ComponentId(component), node_index);
    }
    let connections_graph: Vec<_> = connections
        .into_iter()
        .map(|v| {
            v.into_iter()
                .map(|v| v.into_iter().map(|(a, b)| (map[&a], map[&b])).collect())
                .collect()
        })
        .collect();

    let success = match solve(&connections_graph, graph, PocketId(0)) {
        Ok(success) => success,
        Err(mut failed) => {
            failed.retain_nodes(|g, n| g.edges(n).count() > 0);
            panic!("{:?}", &Dot::new(&failed))
        }
    };

    let final_grid = apply_options(input, success, &options);
    visualize(&final_grid, 2);

    let indices = (0..final_grid[0].len())
        .cartesian_product(0..final_grid.len())
        .filter(|&pos| {
            get(&final_grid, pos).unwrap() != '.' && get(&final_grid, pos).unwrap() != '#'
        })
        .collect_vec();
    let comp = connected_components::connected_components(&indices, |&(x, y)| {
        NEIGHBOR_OFFS
            .into_iter()
            .map(move |offs| (x.wrapping_add_signed(offs.0), y.wrapping_add_signed(offs.1)))
            .filter(|&neighbor_pos| get(&final_grid, neighbor_pos).is_some())
            .filter({
                let value = final_grid.clone();
                move |&neigh_pos| points_into(&value, (x, y), neigh_pos) == Some(true)
            })
            .filter(|&neighbor_pos| get(&final_grid, neighbor_pos) != Some('.'))
    });
    let pos_to_comp: HashMap<(usize, usize), ComponentId> = comp
        .iter()
        .enumerate()
        .flat_map(|(idx, nodes)| {
            nodes
                .into_iter()
                .copied()
                .zip(iter::repeat(ComponentId(idx)))
        })
        .collect();

    visualize_comp(&final_grid, &pos_to_comp, 7);

    let cost = cost(&final_grid);

    format!("{cost}")
}

fn apply_options(
    mut grid: Input,
    success: Graph,
    options: &Vec<Vec<HashMap<(usize, usize), char>>>,
) -> Input {
    assert!(
        success
            .edge_weights()
            .copied()
            .into_group_map()
            .into_iter()
            .all(|(_k, v)| v.into_iter().all_equal())
    );

    for (pocket, option) in success.edge_weights() {
        let res = &options[pocket.0][*option];

        for (pos, c) in res {
            grid[pos.1][pos.0] = *c;
            // visualize(&grid, 5);
            // sleep(Duration::from_millis(1000));
        }
    }

    grid
}

type Graph = StableUnGraph<ComponentId, (PocketId, usize)>;
fn solve(
    connections: &[Vec<Vec<(NodeIndex, NodeIndex)>>],
    mut graph: Graph,
    pocket_idx: PocketId,
) -> Result<Graph, Graph> {
    let Some(my_pocket) = connections.first() else {
        unreachable!()
    };
    assert!(!is_cyclic_undirected(&graph));
    let other_connections = &connections[1..];

    for (option_index, option) in my_pocket.into_iter().enumerate() {
        // set option
        let my_edges = option
            .iter()
            .map(|(a, b)| {
                assert_ne!(a, b);
                graph.add_edge(*a, *b, (pocket_idx, option_index))
            })
            .collect_vec();

        if is_cyclic_undirected(&graph) {
            if other_connections.is_empty() {
                // This might be the correct solution

                if petgraph::algo::connected_components(&petgraph::Graph::from(graph.clone())) == 1
                {
                    return Ok(graph);
                }
            } else {
                for edge in my_edges {
                    graph.remove_edge(edge);
                }

                continue;
            }
        }

        match solve(other_connections, graph, PocketId(pocket_idx.0 + 1)) {
            Ok(success) => return Ok(success),
            Err(failed) => {
                graph = failed;
                for edge in my_edges {
                    graph.remove_edge(edge);
                }
            }
        }
    }
    assert!(!is_cyclic_undirected(&graph));

    Err(graph)
}

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
struct PocketId(usize);

#[derive(Debug, PartialEq, Eq, PartialOrd, Hash, Clone, Copy)]
struct ComponentId(usize);

fn get_pockets(input: &Input) -> Vec<HashSet<(usize, usize)>> {
    let indices = (0..input[0].len())
        .cartesian_product(0..input.len())
        .filter(|&pos| get(input, pos).unwrap() == '.');

    connected_components(&indices.collect_vec(), |&(x, y)| {
        NEIGHBOR_OFFS
            .into_iter()
            .map(move |offs| (x.wrapping_add_signed(offs.0), y.wrapping_add_signed(offs.1)))
            .filter(|&neighbor_pos| get(input, neighbor_pos) == Some('.'))
            .filter(move |&neighbor_pos| points_into(input, neighbor_pos, (x, y)) != Some(false))
    })
}

fn pocket_map(pockets: &Vec<HashSet<(usize, usize)>>) -> HashMap<(usize, usize), PocketId> {
    pockets
        .into_iter()
        .enumerate()
        .flat_map(|(id, nodes)| nodes.into_iter().copied().zip(iter::repeat(PocketId(id))))
        .collect()
}

fn component_map(
    components: &Vec<(HashSet<(usize, usize)>, HashSet<PocketId>)>,
) -> HashMap<(usize, usize), ComponentId> {
    components
        .into_iter()
        .enumerate()
        .flat_map(|(id, (nodes, _))| {
            nodes
                .into_iter()
                .copied()
                .zip(iter::repeat(ComponentId(id)))
        })
        .collect()
}

fn get_components(
    input: &Input,
    pocket_map: &HashMap<(usize, usize), PocketId>,
) -> Vec<(HashSet<(usize, usize)>, HashSet<PocketId>)> {
    let indices = (0..input[0].len())
        .cartesian_product(0..input.len())
        .filter(|&pos| get(input, pos).unwrap() != '.' && get(input, pos).unwrap() != '#');

    connected_components(&indices.collect_vec(), |&(x, y)| {
        NEIGHBOR_OFFS
            .into_iter()
            .map(move |offs| (x.wrapping_add_signed(offs.0), y.wrapping_add_signed(offs.1)))
            .filter(|&neighbor_pos| get(input, neighbor_pos).is_some())
            .filter(move |&neigh_pos| points_into(input, (x, y), neigh_pos) == Some(true))
            .filter(|&neighbor_pos| get(input, neighbor_pos) != Some('.'))
    })
    .into_iter()
    .map(|nodes| {
        let connected_pockets = nodes
            .iter()
            .flat_map(|&(x, y)| {
                NEIGHBOR_OFFS
                    .into_iter()
                    .map(move |offs| (x.wrapping_add_signed(offs.0), y.wrapping_add_signed(offs.1)))
                    .filter(|&neighbor_pos| get(input, neighbor_pos).is_some())
                    .filter(move |&neighbor_pos| {
                        points_into(input, (x, y), neighbor_pos) == Some(true)
                    })
                    .filter_map(|neighbor| pocket_map.get(&neighbor).copied())
            })
            .collect();
        (nodes, connected_pockets)
    })
    .collect()
}

fn get_options_per_pocket(
    pockets: &Vec<HashSet<(usize, usize)>>,
    input: &Input,
) -> Vec<Vec<HashMap<(usize, usize), char>>> {
    pockets
        .into_par_iter()
        .map(|pocket| {
            let mut state = input.clone();
            get_options_for_pocket(input, &mut state, pocket)
        })
        .progress()
        .collect()
}

const OPTIONS: [char; 6] = ['|', '-', 'F', '7', 'L', 'J'];

fn cycle_len(current_state: &Input, start: (usize, usize)) -> Option<usize> {
    let result = dfs(
        (start, None),
        |&((x, y), parent)| {
            NEIGHBOR_OFFS
                .into_iter()
                .map(move |offs| (x.wrapping_add_signed(offs.0), y.wrapping_add_signed(offs.1)))
                .filter(move |&neighbor_pos| Some(neighbor_pos) != parent)
                .filter(|&neighbor_pos| get(current_state, neighbor_pos).is_some())
                .filter(move |&neighbor_pos| {
                    points_into(current_state, (x, y), neighbor_pos) == Some(true)
                })
                .map(move |neighbor| (neighbor, Some((x, y))))
        },
        |&(node, parent)| node == start && parent.is_some(),
    );

    result.map(|path| path.len() - 1)
}

fn get_options_for_pocket(
    original: &Input,
    current_state: &mut Input,
    pocket: &HashSet<(usize, usize)>,
) -> Vec<HashMap<(usize, usize), char>> {
    let start = current_state.clone();
    let Some(&my_pos) = pocket
        .iter()
        .filter(|pos| get(&current_state, **pos) == Some('.'))
        .max_by_key(|&&(x, y)| {
            NEIGHBOR_OFFS
                .into_iter()
                .map(move |offs| (x.wrapping_add_signed(offs.0), y.wrapping_add_signed(offs.1)))
                .filter(|&neighbor_pos| get(current_state, neighbor_pos).is_some())
                .filter(|&neighbor_pos| {
                    points_into(current_state, neighbor_pos, (x, y)) == Some(true)
                })
                .count()
        })
    else {
        return vec![
            pocket
                .iter()
                .map(|pos| (*pos, get(&current_state, *pos).unwrap()))
                .collect(),
        ];
    };

    assert_eq!(get(original, my_pos), Some('.'));

    let mut ret = vec![];
    for option in OPTIONS {
        assert_eq!(*current_state, start);

        if !option_is_okay(my_pos, option, &current_state) {
            continue;
        }
        assert_eq!(current_state[my_pos.1][my_pos.0], '.');

        current_state[my_pos.1][my_pos.0] = option;

        if let Some(len) = cycle_len(&current_state, my_pos) {
            // This contains a cycle
            if len
                != current_state
                    .iter()
                    .map(|line| line.iter().filter(|c| **c != '#').count())
                    .sum()
            {
                current_state[my_pos.1][my_pos.0] = '.';
                continue;
            } else {
                let ret = vec![
                    pocket
                        .iter()
                        .map(|pos| (*pos, get(&current_state, *pos).unwrap()))
                        .collect(),
                ];
                current_state[my_pos.1][my_pos.0] = '.';

                return ret;
            }
        }

        ret.extend(get_options_for_pocket(original, current_state, pocket));
        current_state[my_pos.1][my_pos.0] = '.';
    }

    current_state[my_pos.1][my_pos.0] = '.';

    ret
}

fn option_is_okay((x, y): (usize, usize), option: char, input: &Input) -> bool {
    NEIGHBOR_OFFS
        .into_iter()
        .map(move |offs| (x.wrapping_add_signed(offs.0), y.wrapping_add_signed(offs.1)))
        .filter(|&neighbor_pos| {
            let neighbor = get(input, neighbor_pos).unwrap_or('#');
            if neighbor != '.' {
                points_into_source_changes(option, (x, y), neighbor_pos).unwrap()
                    == points_into_source_changes(neighbor, neighbor_pos, (x, y)).unwrap()
            } else {
                true
            }
        })
        .collect_vec()
        .len()
        == 4
}

fn option_connections(
    input: &Input,
    component_map: HashMap<(usize, usize), ComponentId>,
    pockets: Vec<Vec<HashMap<(usize, usize), char>>>,
) -> Vec<Vec<Vec<(ComponentId, ComponentId)>>> {
    pockets
        .into_iter()
        .map(|options| {
            options
                .into_iter()
                .map(|option| get_connections_from_option(input, &component_map, option))
                .collect()
        })
        .collect()
}

fn offsets_for_char(c: char) -> [(isize, isize); 2] {
    match c {
        '|' => [(0, 1), (0, -1)],
        '-' => [(1, 0), (-1, 0)],
        'F' => [(1, 0), (0, 1)],
        '7' => [(-1, 0), (0, 1)],
        'L' => [(1, 0), (0, -1)],
        'J' => [(-1, 0), (0, -1)],

        _ => unreachable!(),
    }
}

fn get_connections_from_option(
    input: &Input,
    component_map: &HashMap<(usize, usize), ComponentId>,
    option: HashMap<(usize, usize), char>,
) -> Vec<(ComponentId, ComponentId)> {
    option
        .iter()
        .map(|(pos, _c)| {
            assert!(!component_map.contains_key(pos));
            let [a, b] = bfs_reach(*pos, |&(x, y)| match option.get(&(x, y)) {
                Some(c) => offsets_for_char(*c)
                    .map(move |offs| (x.wrapping_add_signed(offs.0), y.wrapping_add_signed(offs.1)))
                    .into_iter()
                    .filter(|&neighbor_pos| get(input, neighbor_pos).is_some())
                    .collect(),
                None => vec![],
            })
            .filter(|pos| !option.contains_key(pos))
            .collect_array()
            .unwrap();

            (component_map[&a], component_map[&b])
        })
        .map(|(a, b)| if a < b { (a, b) } else { (b, a) })
        .unique()
        .collect()
}

#[cfg(test)]
mod tests {
    use std::sync::LazyLock;

    use super::*;

    const EXAMPLE: &str = include_str!("../example/day9.txt");
    const EXAMPLE_LARGE: &str = include_str!("../example/day9_large.txt");
    const EXAMPLE_SOLVED: LazyLock<Vec<Vec<char>>> =
        LazyLock::new(|| parse("F-7#F7\nL7|FJ|\nFJLJFJ\nL7F7L7\nFJ|L7|\nL-J#LJ"));

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), "290521");
        assert_eq!(part1(&parse(EXAMPLE_LARGE)), "1853455");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), "662985");
        assert_eq!(part2(&parse(EXAMPLE_LARGE)), "2663193");
    }

    #[test]
    fn not_ok() {
        let input = parse("F..7\nL..J");

        // assert!(!option_is_okay((1, 1), '7', &input));
        assert!(!option_is_okay((1, 0), '|', &input));

        let example = parse(EXAMPLE);
        assert!(!option_is_okay((2, 5), 'L', &example));
        assert!(option_is_okay((1, 1), '7', &example));
        assert!(option_is_okay((2, 1), '|', &example));

        for y in 0..EXAMPLE_SOLVED.len() {
            for x in 0..EXAMPLE_SOLVED[y].len() {
                assert!(option_is_okay(
                    (x, y),
                    EXAMPLE_SOLVED[y][x],
                    &EXAMPLE_SOLVED
                ))
            }
        }
    }
}
