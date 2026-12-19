type Range = std::range::Range<i64>;

use crate::common::io::read_file;

#[derive(Debug)]
enum Condition {
    Lt(i64),
    Gt(i64),
    AlwaysSatisfied,
}

#[derive(Debug)]
enum Operation {
    PlusEquals(i64),
    ConstMinusAcc(i64),
}

pub fn run(file_path: &str) -> (i64, i64) {
    let input_text = read_file(file_path);
    let instructions = input_text.lines().map(parse_instruction).collect::<Vec<_>>();

    (part_1(&instructions), part_2(&instructions))
}

fn part_1(instructions: &[(Operation, Condition)]) -> i64 {
    let mut acc = 2026;
    for (op, condition) in instructions {
        if condition.satisfied(acc) {
            acc = op.apply(acc);
        }
    }
    acc
}

fn part_2(instructions: &[(Operation, Condition)]) -> i64 {
    let mut ranges = vec![Range::from(2026..2027)];
    let mut next_ranges = Vec::new();
    for (op, cond) in instructions.iter().rev() {
        let (sat, non_sat) = (cond.satisfying_range(), cond.non_satisfying_range());
        next_ranges.clear();
        next_ranges.extend(ranges.iter().filter_map(|r| intersect(&op.undo_on(r), &sat)));
        next_ranges.extend(ranges.iter().filter_map(|r| intersect(r, &non_sat)));
        merge_ranges(&mut next_ranges);
        std::mem::swap(&mut ranges, &mut next_ranges);
    }
    ranges.iter().map(|r| r.end - r.start).sum()
}

fn intersect(p: &Range, q: &Range) -> Option<Range> {
    let max_start = p.start.max(q.start);
    let min_end = p.end.min(q.end);
    let maybe_res = Range::from(max_start..min_end);

    if maybe_res.is_empty() {
        None
    } else {
        Some(maybe_res)
    }
}

fn merge_ranges(ranges: &mut Vec<Range>) {
    ranges.sort_by_key(|r| r.start);
    let mut i_write = 0;
    for i in 0..ranges.len() {
        let cur = ranges[i];
        let last = &mut ranges[i_write];
        if last.end >= cur.start {
            last.end = cur.end.max(last.end);
        } else {
            i_write += 1;
            ranges[i_write] = cur;
        }
    }
    ranges.truncate(i_write + 1);
}

fn parse_instruction(line: &str) -> (Operation, Condition) {
    let rhs = line.strip_prefix("acc = ").expect("all lines start with `acc = `");
    match rhs.split_once(" if acc ") {
        Some((operation, cond_str)) => {
            let threhsold = cond_str[2..].parse::<i64>().unwrap();
            let condition = match cond_str.as_bytes()[0] {
                b'<' => Condition::Lt(threhsold),
                b'>' => Condition::Gt(threhsold),
                _ => panic!("Bad cond_str: {cond_str}"),
            };
            (parse_operation(operation), condition)
        }
        None => (parse_operation(rhs), Condition::AlwaysSatisfied),
    }
}

fn parse_operation(op: &str) -> Operation {
    if let Some((acc, cnst_str)) = op.split_once(" + ") {
        let cnst = cnst_str.parse::<i64>().unwrap();
        debug_assert_eq!(acc, "acc");
        return Operation::PlusEquals(cnst);
    }
    if let Some((cnst_str, acc)) = op.split_once(" - ") {
        let cnst = cnst_str.parse::<i64>().unwrap();
        debug_assert_eq!(acc, "acc");
        return Operation::ConstMinusAcc(cnst);
    }
    panic!("Bad operation: `{op}`");
}

impl Operation {
    fn apply(&self, acc: i64) -> i64 {
        match self {
            Operation::ConstMinusAcc(cnst) => cnst - acc,
            Operation::PlusEquals(cnst) => cnst + acc,
        }
    }

    fn undo_on(&self, r: &Range) -> Range {
        match self {
            Operation::ConstMinusAcc(cnst) => {
                Range { start: cnst - (r.end - 1), end: cnst - r.start + 1 }
            }
            Operation::PlusEquals(cnst) => Range { start: r.start - cnst, end: r.end - cnst },
        }
    }
}

impl Condition {
    fn satisfied(&self, acc: i64) -> bool {
        self.satisfying_range().contains(&acc)
    }

    fn satisfying_range(&self) -> Range {
        match self {
            Condition::Gt(threshold) => Range::from(*threshold + 1..i64::MAX),
            Condition::Lt(threshold) => Range::from(i64::MIN..*threshold),
            Condition::AlwaysSatisfied => Range::from(i64::MIN..i64::MAX),
        }
    }

    fn non_satisfying_range(&self) -> Range {
        match self {
            Condition::Gt(threshold) => Range::from(i64::MIN..*threshold + 1),
            Condition::Lt(threshold) => Range::from(*threshold..i64::MAX),
            Condition::AlwaysSatisfied => Range::from(0..0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_1_example() {
        let lines = [
            "acc = acc + 48 if acc < 460",
            "acc = 1538 - acc",
            "acc = 2109 - acc if acc > 1055",
            "acc = acc + 513",
            "acc = acc + -8 if acc > 1554",
            "acc = 3937 - acc",
            "acc = 4773 - acc if acc > 2385",
            "acc = acc + 1 if acc > 2380",
            "acc = 4765 - acc if acc < 2382",
            "acc = acc + -1 if acc < 2384",
            "acc = 4769 - acc if acc < 2385",
            "acc = acc + -359",
        ];
        let instructions = lines.iter().map(|&l| parse_instruction(l)).collect::<Vec<_>>();
        assert_eq!(part_1(&instructions), 3545);
    }

    #[test]
    fn test_merge() {
        let mut ranges = vec![
            Range::from(0..1),
            Range::from(1..5),
            // last in group is swallowed by second
            Range::from(8..13),
            Range::from(11..20),
            Range::from(15..18),
            // randos
            Range::from(24..25),
            Range::from(40..45),
            Range::from(80..85),
        ];
        merge_ranges(&mut ranges);
        let expected = vec![
            Range::from(0..5),
            Range::from(8..20),
            Range::from(24..25),
            Range::from(40..45),
            Range::from(80..85),
        ];
        assert_eq!(ranges, expected);
    }
    #[test]
    fn part_2_example() {
        let lines = [
            "acc = acc + 48 if acc < 460",
            "acc = 1538 - acc",
            "acc = 2109 - acc if acc > 1055",
            "acc = acc + 513",
            // 1550 -> 1550
            // 1554 -> 1554
            // 1555 -> 1547
            "acc = acc + -8 if acc > 1554",
            "acc = 3937 - acc",
            "acc = 4773 - acc if acc > 2385",
            // can't get 2381
            "acc = acc + 1 if acc > 2380",
            "acc = 4765 - acc if acc < 2382",
            "acc = acc + -1 if acc < 2384",
            "acc = 4769 - acc if acc < 2385",
            "acc = acc + -359",
        ];
        let instructions = lines.iter().map(|&l| parse_instruction(l)).collect::<Vec<_>>();
        assert_eq!(part_2(&instructions), 40);
    }
}
