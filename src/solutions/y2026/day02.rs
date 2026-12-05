use crate::common::io::read_file;

pub fn run(file_path: &str) -> (usize, usize) {
    let slots = read_file(file_path)
        .trim()
        .chars()
        .map(to_slot_index)
        .collect::<Vec<_>>();

    (count_moves(&slots), maximize_moves(&slots))
}

fn count_moves(slots: &[usize]) -> usize {
    let mut res = 0;
    let mut cur_slot = 0;
    for next_slot in slots {
        res += distance(cur_slot, *next_slot);
        cur_slot = *next_slot;
    }
    res
}

fn maximize_moves(slots: &[usize]) -> usize {
    let mut counts = [0; 6];
    for &c in slots {
        counts[c] += 1;
    }

    // we want to start with r, and reverse order: r v b g y o
    let (mut res, mut cur) = (0, 0);
    for color in [0, 5, 4, 3, 2, 1] {
        let n = counts[color];
        if n == 0 {
            continue;
        }

        res += distance(cur, color) + (n - 1) * 6;
        cur = color;
    }
    res
}

fn distance(cur: usize, mut next: usize) -> usize {
    if next <= cur {
        next += 6
    }
    next - cur
}

fn to_slot_index(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Unexpected character: {c}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mini_examples_count_moves() {
        let test_cases = [("roygbv", 11), ("vbgyor", 30), ("vvvvvv", 35)];
        for (input, expected) in test_cases {
            let chars = input.chars().map(to_slot_index).collect::<Vec<_>>();
            assert_eq!(count_moves(&chars), expected);
        }
    }

    #[test]
    fn mini_examples_maximize_moves() {
        let test_cases = [
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ];
        for (input, expected) in test_cases {
            let chars = input.chars().map(to_slot_index).collect::<Vec<_>>();
            assert_eq!(maximize_moves(&chars), expected);
        }
    }
}
