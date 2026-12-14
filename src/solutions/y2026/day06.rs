use std::collections::VecDeque;

use crate::common::{io::read_file, Point};

pub fn run(file_path: &str) -> (usize, String) {
    let input_text = read_file(file_path);
    let graph = build_adj_list(&input_text);

    // we may not need to collect in degrees. Just inline extra logi in corners' filter below.
    let in_degree = graph.iter().map(|n| n.len()).collect::<Vec<_>>();
    let corners = (0..in_degree.len()).filter(|&i| in_degree[i] == 2).collect::<Vec<_>>();
    assert!(corners.len() == 4);

    let num_nodes = graph.iter().filter(|n| n.len() > 0).count();
    let edge_len = num_nodes.isqrt();
    assert!(edge_len * edge_len == num_nodes);
    assert!(edge_len % 2 == 1);

    // let's call corners a,b,c,d.
    let distance_to_a = get_distances_to(&graph, corners[0]);
    let b = *corners.iter().find(|&&n| distance_to_a[n].unwrap() == edge_len - 1).unwrap();
    let distance_to_b = get_distances_to(&graph, b);

    let mut middle: Option<usize> = None; // this is an i_node not a label
    let mut pos_1_2_3_2026: Vec<Point> = Vec::new();
    for n in (0..graph.len()).filter(|&n| graph[n].len() > 0) {
        let i = (distance_to_a[n].unwrap() + distance_to_b[n].unwrap() - (edge_len - 1)) / 2;
        let j = (distance_to_a[n].unwrap() - distance_to_b[n].unwrap() + (edge_len - 1)) / 2;
        if n == 0 || n == 1 || n == 2 || n == 2025 {
            pos_1_2_3_2026.push(Point { i: i as i32, j: j as i32 });
        }
        if i == edge_len / 2 && j == edge_len / 2 {
            middle = Some(n);
        }
    }

    let mut res = None;
    let target_1 = Point { i: 46, j: 29 };
    let target_2 = Point { i: 28, j: 58 };
    let target_3 = Point { i: 55, j: 34 };

    let target_diff_1 = target_2 - target_1;
    let target_diff_2 = target_3 - target_1;

    let mut diffs = [
        pos_1_2_3_2026[1] - pos_1_2_3_2026[0],
        pos_1_2_3_2026[2] - pos_1_2_3_2026[0],
        pos_1_2_3_2026[3] - pos_1_2_3_2026[0],
    ];
    for mirror in [false, true] {
        if mirror {
            diffs.iter_mut().for_each(|f| f.transpose());
        }
        for _ in 0..4 {
            if diffs[0] == target_diff_1 && diffs[1] == target_diff_2 {
                res = Some(target_1 + diffs[2]);
            }
            diffs.iter_mut().for_each(|f| f.rotate_clockwise());
        }
    }

    let coords = res.unwrap();
    let dispaly = format!("{},{}", coords.i + 1, coords.j + 1);
    (middle.unwrap() + 1, dispaly)
}

fn get_distances_to(graph: &[Vec<usize>], source: usize) -> Vec<Option<usize>> {
    let mut distance_to_source = vec![None; graph.len()];
    distance_to_source[source] = Some(0);
    let mut q = VecDeque::from([source]);
    while let Some(cur) = q.pop_front() {
        let neigh_dist = 1 + distance_to_source[cur].expect("distance already worked out");
        for &neigh in &graph[cur] {
            if distance_to_source[neigh].is_none() {
                q.push_back(neigh);
                distance_to_source[neigh] = Some(neigh_dist);
            }
        }
    }
    distance_to_source
}

pub fn build_adj_list(input_text: &str) -> Vec<Vec<usize>> {
    let mut adj_list: Vec<Vec<usize>> = Vec::new();
    for line in input_text.lines() {
        let (raw_node, raw_neighbors) = line.split_once('-').unwrap();
        let cur = raw_node.parse::<usize>().unwrap() - 1;
        for n in raw_neighbors.split(',').map(|n| n.parse::<usize>().unwrap() - 1) {
            let needed = cur.max(n) + 1;
            if adj_list.len() < needed {
                adj_list.resize_with(needed, Vec::new);
            }
            adj_list[cur].push(n);
            adj_list[n].push(cur);
        }
    }
    adj_list
}

/*


4--9--2--A--B
|  |  |  |  |
1--6--5--C--D
|  |  |  |  |
3--8--7--E--F
|  |  |  |  |
G--H--J--K--L
|  |  |  |  |
Q--P--N--O--M


 -- --2-- --
|  |  |  |  |
 --6--5--C--
|  |  |  |  |
3--8--7--E--F
|  |  |  |  |
 --H--J--K--
|  |  |  |  |
 -- --N-- --


*/
