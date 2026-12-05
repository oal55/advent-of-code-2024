use std::collections::HashMap;

use crate::common::io::read_file;

pub fn run(file_path: &str) -> (u64, u64) {
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for line in read_file(file_path).lines() {
        *counts.entry(line.parse().unwrap()).or_insert(0) += 1;
    }
    let mut vals_and_counts = counts.into_iter().collect::<Vec<_>>();
    vals_and_counts.sort_by_key(|(_, freq)| *freq);

    let p1 = vals_and_counts
        .iter()
        .rev()
        .map(|(val, _)| val)
        .take(3)
        .product();

    let p2 = vals_and_counts.iter().map(|(val, _)| val).take(3).product();

    (p1, p2)
}
