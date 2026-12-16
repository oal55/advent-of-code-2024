use std::collections::{HashMap, VecDeque};

use crate::{
    common::{io::read_file, Point},
    solutions::y2026::day07::Resolver::{Between, Literal, Offset},
};

type Graph = HashMap<String, Vec<String>>;
type Resolvers = HashMap<String, Resolver>;
type Indegrees = HashMap<String, i32>;

// pub struct Labeler<'a> {
//     labels: Vec<&'a str>,         // id -> label
//     ids: HashMap<&'a str, usize>, // label -> id
// }

// impl<'a> Labeler<'a> {
//     pub fn new() -> Self {
//         Self { labels: Vec::new(), ids: HashMap::new() }
//     }

//     fn intern(&mut self, label: &'a str) -> usize {
//         match self.ids.get(label) {
//             Some(node_id) => *node_id,
//             None => {
//                 let new_node_id = self.labels.len();
//                 self.ids.insert(label, new_node_id);
//                 self.labels.push(label);
//                 new_node_id
//             }
//         }
//     }
//     fn label(&self, id: usize) -> &str {
//         return &self.labels[id];
//     }
//     fn id(&self, label: &str) -> usize {
//         self.ids.get(label).copied().unwrap()
//     }
// }

pub fn run(file_path: &str) -> (usize, usize) {
    let input_text = read_file(file_path);

    let (graph, resolvers) = parse_adj_list_from_lines(&input_text);
    let mut in_degrees = get_in_degrees(&graph);

    let free_nodes =
        in_degrees.iter().filter(|(_, &in_degree)| in_degree == 0).map(|(node, _)| node.clone());

    let mut coords: HashMap<String, Point> = HashMap::new();
    let mut q = VecDeque::from_iter(free_nodes);
    println!("q: {:?}", q);
    println!("in_degrees: {:?}", in_degrees);
    while let Some(node) = q.pop_front() {
        let maybe_r = resolvers.get(&node);
        if maybe_r.is_none() {
            continue;
        }
        let r = maybe_r.unwrap();
        let point = match r {
            Literal(p) => *p,
            Offset(offset, from) => *coords.get(from).unwrap() + *offset,
            Between(p, q) => (*coords.get(p).unwrap() + *coords.get(q).unwrap()).div(2),
        };
        coords.insert(node.clone(), point.clone());
        for neigh in graph.get(&node).unwrap() {
            in_degrees.entry(neigh.clone()).and_modify(|in_deg| {
                *in_deg -= 1;
                if *in_deg == 0 {
                    q.push_back(neigh.clone());
                }
            });
        }
    }

    let shovel = coords.get("SHOVEL").unwrap();
    println!("shovel: {shovel}");

    (0, 0)
}

// fn part_1(input_text: &str) {
//     let (adj_list, resolvers) = parse_adj_list_from_lines(input_text);
// }

#[derive(Clone, Debug)]
enum Resolver {
    Literal(Point),
    Offset(Point, String), // (i,j) from X
    Between(String, String),
}

fn parse_adj_list_from_lines(lines: &str) -> (Graph, Resolvers) {
    let mut adj_list = HashMap::new();
    let mut resolvers = HashMap::new();

    let make_point = |coords: &str| {
        let (i, j) = coords.split_once(',').expect("clause is `i,j from <X>`");
        Point { i: i.parse::<i32>().unwrap(), j: j.parse::<i32>().unwrap() }
    };

    for line in lines.lines() {
        let (node, clause) = line.split_once(" is ").expect("line is of form 'X is <clause>'");
        adj_list.entry(node.into()).or_insert(Vec::new());
        if let Some(rest) = clause.strip_prefix("between ") {
            let (fi, se) = rest.split_once(" and ").expect("clause is `between <X> and <Y>`");
            adj_list.entry(fi.into()).or_insert(Vec::new()).push(node.into());
            adj_list.entry(se.into()).or_insert(Vec::new()).push(node.into());
            resolvers.insert(node.into(), Resolver::Between(fi.into(), se.into()));
        } else if let Some((coords, from)) = clause.split_once(" from ") {
            adj_list.entry(from.into()).or_insert(Vec::new()).push(node.into());
            resolvers.insert(node.into(), Resolver::Offset(make_point(coords), from.into()));
        } else if let Some(coords) = clause.strip_prefix("at ") {
            resolvers.insert(node.into(), Resolver::Literal(make_point(coords)));
        } else {
            panic!("Unrecognized line: `{line}`");
        }
    }

    (adj_list, resolvers)
}

fn get_in_degrees(graph: &Graph) -> Indegrees {
    let mut in_degrees = HashMap::new();
    graph.iter().for_each(|(node, neighbors)| {
        in_degrees.entry(node.clone()).or_insert(0);
        for n in neighbors {
            *in_degrees.entry(n.clone()).or_insert(0) += 1;
        }
    });
    in_degrees
}
