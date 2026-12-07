use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::Write,
    path::PathBuf,
};

use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;
use kinded::Kinded;
use pathfinding::directed::bfs::bfs_reach;
use petgraph::{
    Direction,
    dot::{self, Config},
    graph::NodeIndex,
    stable_graph::StableDiGraph,
    visit::EdgeRef,
};

type Input = HashMap<String, Vec<Kind>>;

#[derive(Debug, Clone, Kinded)]
enum Kind {
    Absolute(i32, i32),
    Offset(i32, i32, String),
    Between(String, String),
}

#[aoc_generator(day7)]
fn parse(input: &str) -> Input {
    input
        .lines()
        .map(|line| {
            let (name, rest) = line.split(" is ").collect_tuple().unwrap();

            let kind = if let Some(pos) = rest.strip_prefix("at ") {
                let (x, y) = pos.split(',').collect_tuple().unwrap();

                Kind::Absolute(x.parse().unwrap(), y.parse().unwrap())
            } else if let Some(betweens) = rest.strip_prefix("between ") {
                let (a, b) = betweens.split(" and ").collect_tuple().unwrap();

                Kind::Between(a.to_owned(), b.to_owned())
            } else {
                let (offs, other) = rest.split(" from ").collect_tuple().unwrap();

                let (x, y) = offs.split(',').collect_tuple().unwrap();

                Kind::Offset(x.parse().unwrap(), y.parse().unwrap(), other.to_owned())
            };

            (name.to_owned(), kind)
        })
        .into_group_map()
}

#[aoc(day7, part1)]
fn part1(input: &Input) -> String {
    let res = get_pos_part_1("SHOVEL", input);

    let res_new = find_pos(input, "SHOVEL");
    assert_eq!(res, res_new);

    format!("{},{}", res.0, res.1)
}

fn get_pos_part_1(name: &str, lookup: &HashMap<String, Vec<Kind>>) -> (i32, i32) {
    match &lookup.get(name).unwrap_or_else(|| panic!("{}", name))[0] {
        Kind::Absolute(x, y) => (*x, *y),
        Kind::Offset(x_offs, y_offs, other) => {
            let (x, y) = get_pos_part_1(other, lookup);
            (x.strict_add(*x_offs), y.strict_add(*y_offs))
        }
        Kind::Between(a, b) => {
            let a = get_pos_part_1(a, lookup);
            let b = get_pos_part_1(b, lookup);

            ((a.0 + b.0) / 2, (a.1 + b.1) / 2)
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
enum EdgeKind {
    Offset(i32, i32),
    SameOffset(NodeIndex),
}

#[aoc(day7, part2)]
fn part2(input: &Input) -> String {
    let (x, y) = find_pos(input, "X");

    format!("{x},{y}")
}

fn find_pos(input: &Input, goal: &str) -> (i32, i32) {
    let mut rules = input.clone();

    let mut graph = petgraph::stable_graph::StableDiGraph::<&str, EdgeKind>::new();
    let mut index_map = HashMap::new();
    let goal_index = graph.add_node(goal);
    index_map.insert(goal, goal_index);
    for (name, rules) in input {
        if !index_map.contains_key(name.as_str()) {
            let index = graph.add_node(name);
            index_map.insert(name, index);
        }
        for rule in rules {
            match rule {
                Kind::Absolute(_, _) => {}
                Kind::Offset(x, y, o) => {
                    if !index_map.contains_key(o.as_str()) {
                        let index = graph.add_node(o);
                        index_map.insert(o, index);
                    }
                    graph.add_edge(
                        index_map[name.as_str()],
                        index_map[o.as_str()],
                        EdgeKind::Offset(*x, *y),
                    );
                    graph.add_edge(
                        index_map[o.as_str()],
                        index_map[name.as_str()],
                        EdgeKind::Offset(-*x, -*y),
                    );
                }
                Kind::Between(a, b) => {
                    for o in [a, b] {
                        if !index_map.contains_key(o.as_str()) {
                            let index = graph.add_node(o);
                            index_map.insert(o, index);
                        }
                    }

                    graph.add_edge(
                        index_map[name.as_str()],
                        index_map[a.as_str()],
                        EdgeKind::SameOffset(index_map[b.as_str()]),
                    );
                    graph.add_edge(
                        index_map[name.as_str()],
                        index_map[b.as_str()],
                        EdgeKind::SameOffset(index_map[a.as_str()]),
                    );
                }
            }
        }
    }

    for node in graph.node_weights() {
        rules.entry((*node).to_owned()).or_default();
    }

    let keep: HashSet<NodeIndex> =
        bfs_reach(goal_index, |n| graph.neighbors_undirected(*n)).collect();

    let to_remove: Vec<_> = graph
        .node_indices()
        .filter(|node| !keep.contains(node))
        .collect();

    for node in to_remove {
        graph.remove_node(node);
    }

    let mut known = HashMap::new();

    do_propagation(&graph, &mut known, &rules, &index_map);

    emit_graph(&graph, goal, &known);

    validate(&rules, &known, &index_map);

    known[&goal_index]
}

fn emit_graph(
    graph: &StableDiGraph<&str, EdgeKind>,
    goal: &str,
    known: &HashMap<NodeIndex, (i32, i32)>,
) {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("visualizations/day7.dot");
    let mut file = File::create(path).unwrap();
    write!(
        file,
        "{:?}",
        dot::Dot::with_attr_getters(
            &graph,
            &[Config::EdgeNoLabel, Config::NodeNoLabel],
            &|_graph, e| {
                let w = e.weight();
                let l = match w {
                    EdgeKind::Offset(x, y) => format!("Offs({x},{y})"),
                    EdgeKind::SameOffset(node_index) => {
                        format!(
                            "Same({})",
                            graph.node_weight(*node_index).unwrap_or(&"REMOVED")
                        )
                    }
                };
                format!("label=\"{l}\"")
            },
            &|_graph, n| {
                let name = n.1;

                let color = if *name == goal {
                    format!("color=red")
                } else {
                    String::new()
                };

                format!("{color} label=\"{name}, {:?}\"", known.get(&n.0))
            }
        )
    )
    .unwrap();
}

fn validate(
    rules: &Input,
    known: &HashMap<NodeIndex, (i32, i32)>,
    index_map: &HashMap<&str, NodeIndex>,
) {
    for (node_name, rules) in rules {
        let node = index_map[node_name.as_str()];

        for rule in rules {
            match rule {
                Kind::Absolute(x, y) => {
                    if let Some(known) = known.get(&node) {
                        assert_eq!(known, &(*x, *y), "{}", node_name);
                    }
                }
                Kind::Offset(x, y, o) => {
                    let Some(our) = known.get(&node) else {
                        continue;
                    };

                    let Some(other) = known.get(&index_map[o.as_str()]) else {
                        continue;
                    };

                    assert_eq!(our, &(other.0 + *x, other.1 + *y), "{}", node_name);
                }
                Kind::Between(a, b) => {
                    let Some(our) = known.get(&node) else {
                        continue;
                    };

                    let Some(a) = known.get(&index_map[a.as_str()]) else {
                        continue;
                    };

                    let Some(b) = known.get(&index_map[b.as_str()]) else {
                        continue;
                    };

                    let should_be = ((a.0 + b.0) / 2, (a.1 + b.1) / 2);

                    assert_eq!(our, &should_be, "{}", node_name);
                }
            }
        }
    }
}

fn assign(known: &mut HashMap<NodeIndex, (i32, i32)>, node: NodeIndex, pos: (i32, i32)) -> bool {
    match known.get(&node) {
        Some(&existing) => {
            assert_eq!(
                existing, pos,
                "Conflicting deductions for {:?}: {:?} vs {:?}",
                node, existing, pos
            );
            false
        }
        None => {
            known.insert(node, pos);
            true
        }
    }
}

fn do_propagation<'a>(
    graph: &StableDiGraph<&'a str, EdgeKind>,
    known: &mut HashMap<NodeIndex, (i32, i32)>,
    rules: &'a Input,
    index_map: &HashMap<&str, NodeIndex>,
) {
    // Abs
    for node in graph.node_indices() {
        let &name = graph.node_weight(node).unwrap();
        if let Some(pos) = rules[name].iter().find_map(|k| {
            if let Kind::Absolute(x, y) = k {
                Some((*x, *y))
            } else {
                None
            }
        }) {
            known.insert(node, pos);
        }
    }

    let mut changed;
    loop {
        validate(rules, known, index_map);
        changed = false;
        for node in graph.node_indices() {
            if let Some(&my_pos) = known.get(&node) {
                // Push
                for edge in graph.edges_directed(node, Direction::Outgoing) {
                    match edge.weight() {
                        EdgeKind::Offset(x, y) => {
                            let target = edge.target();
                            if known.contains_key(&target) {
                                // Already known
                                continue;
                            }

                            let target_pos = (my_pos.0.strict_add(-*x), my_pos.1.strict_add(-*y));

                            assign(known, target, target_pos);
                            changed = true;
                        }
                        EdgeKind::SameOffset(node_index) => {
                            if known.contains_key(&node_index) {
                                // Already known
                                continue;
                            }

                            let target = edge.target();
                            let Some(&target_pos) = known.get(&target) else {
                                continue;
                            };

                            let Some(&my_pos) = known.get(&node) else {
                                continue;
                            };

                            let x = target_pos.0 + (my_pos.0 - target_pos.0) * 2;
                            let y = target_pos.1 + (my_pos.1 - target_pos.1) * 2;

                            assign(known, *node_index, (x, y));
                            changed = true;
                        }
                    }
                }
            } else {
                // Pull
                for edge in graph.edges_directed(node, Direction::Outgoing) {
                    match edge.weight() {
                        EdgeKind::Offset(_, _) => {}
                        EdgeKind::SameOffset(node_index) => {
                            let target = edge.target();

                            if let Some(&a) = known.get(&target)
                                && let Some(&b) = known.get(node_index)
                            {
                                let my_pos = ((a.0 + b.0) / 2, (a.1 + b.1) / 2);

                                assign(known, node, my_pos);
                                changed = true;
                            }
                        }
                    }
                }
            }

            if !known.contains_key(&node) {
                for [a, b] in graph
                    .edges_directed(node, Direction::Outgoing)
                    .filter_map(|e| {
                        if let EdgeKind::SameOffset(node_index) = e.weight() {
                            Some(node_index)
                        } else {
                            None
                        }
                    })
                    .array_combinations()
                {
                    if a == b {
                        continue;
                    }
                    assert_ne!(a, b);

                    // Do same offset mappings
                    let mut a = *a;
                    let mut b = *b;
                    let mut offs = (0, 0);
                    for _ in 0..2 {
                        if let Some(other) =
                            graph.node_indices().filter(|i| *i != node).find(|node| {
                                let other_edges = graph
                                    .edges_directed(*node, Direction::Outgoing)
                                    .filter_map(|e| {
                                        if let EdgeKind::SameOffset(node_index) = e.weight() {
                                            Some(node_index)
                                        } else {
                                            None
                                        }
                                    })
                                    .collect_vec();

                                other_edges.contains(&&a) && other_edges.contains(&&b)
                            })
                        {
                            assert_ne!(node, other);
                            if let Some(&other) = known.get(&other) {
                                assign(known, node, (other.0 + offs.0, other.1 + offs.1));
                                changed = true;
                                break;
                            }
                        }

                        let Some((a_edge, b_edge)) = graph
                            .edges_directed(a, Direction::Outgoing)
                            .cartesian_product(graph.edges_directed(b, Direction::Outgoing))
                            .find(|(a_edge, b)| a_edge.weight() == b.weight())
                        else {
                            break;
                        };

                        a = a_edge.target();
                        b = b_edge.target();
                        let EdgeKind::Offset(x, y) = a_edge.weight() else {
                            unreachable!()
                        };
                        offs.0 += x;
                        offs.1 += y;
                    }
                }
            }

            {
                let same_edges = graph
                    .edges_directed(node, Direction::Outgoing)
                    .filter_map(|k| match k.weight() {
                        EdgeKind::SameOffset(node_index) => Some((k.target(), *node_index)),
                        EdgeKind::Offset(_, _) => None,
                    })
                    .collect_vec();

                // Keep one orientation of each complete reciprocal pair.
                let same_pairs = same_edges
                    .iter()
                    .filter_map(|&(a, b)| {
                        (a.index() < b.index() && same_edges.contains(&(b, a))).then_some((a, b))
                    })
                    .unique()
                    .collect_vec();

                for ((a, b), (c, d)) in same_pairs.iter().tuple_combinations() {
                    let Some(shared) = [*a, *b].into_iter().find(|n| [*c, *d].contains(n)) else {
                        continue;
                    };

                    let other_a = if *a == shared { *b } else { *a };
                    let other_b = if *c == shared { *d } else { *c };

                    if other_a == other_b {
                        continue;
                    }

                    for (from, to) in [(other_a, other_b), (other_b, other_a)] {
                        if let Some(&pos) = known.get(&from) {
                            if let Some(&existing) = known.get(&to) {
                                assert_eq!(existing, pos);
                            } else {
                                assign(known, to, pos);
                                changed = true;
                            }
                        }
                    }
                }
            }
        }

        if !changed {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../example/day7.txt");

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), "10185,13797");
    }
}
