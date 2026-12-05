use std::{collections::HashMap, io::BufRead};

use crate::common::io::file_reader;

pub fn run(file_path: &str) -> (i32, i32) {
    let numbers = file_reader(file_path)
        .lines()
        .map(|l| l.unwrap().parse::<i32>().unwrap())
        .collect::<Vec<_>>();

    let mut frequencies = HashMap::new();
    for num in &numbers {
        *frequencies.entry(num).or_insert(0) += 1
    }

    let mut ordered_nums = Vec::new();
    for (&&num, &freq) in &frequencies {
        ordered_nums.push((num, freq));
    }
    ordered_nums.sort_by(|p, q| p.1.cmp(&q.1).reverse());

    let p1 = ordered_nums
        .iter()
        .take(3)
        .fold(1, |acc, (num, _)| acc * num);

    let p2 = ordered_nums
        .iter()
        .rev()
        .take(3)
        .fold(1, |acc, (num, _)| acc * num);
    (p1, p2)
}
