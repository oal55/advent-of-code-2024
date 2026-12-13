use std::{collections::VecDeque, str::FromStr};

use crate::common::io::read_file;

const U64_MASK: u64 = 0b111u64 << 60;
const DISPLAY_LIMIT: u64 = 10_000;

pub fn run(file_path: &str) -> (u64, u64) {
    let input_text = read_file(file_path);
    let keys = input_text
        .split_whitespace()
        .map(|s| s.parse::<Key>().unwrap())
        .collect::<Vec<_>>();

    count_nums(&keys)
}

fn count_nums(keys: &[Key]) -> (u64, u64) {
    let mut queue = VecDeque::from([0u64]);

    // reachable_nums[i] == None if we haven't seen this num
    // reachable_nums[i] == Some(k) if we can reach this num in k moves.
    let mut reachable_nums: Vec<Option<u64>> = vec![None; DISPLAY_LIMIT as usize];
    reachable_nums[0] = Some(0);

    while let Some(num) = queue.pop_front() {
        let cur_key_presses = reachable_nums[num as usize].expect("to have seen this");
        let next_key_presses = cur_key_presses + 1;
        for key in keys {
            let res = key.press(num);
            if reachable_nums[res as usize].is_none() {
                queue.push_back(res);
                reachable_nums[res as usize] = Some(next_key_presses);
            }
        }
    }

    (
        (0..DISPLAY_LIMIT)
            .filter(|&n| reachable_nums[n as usize].is_some_and(|num_presses| num_presses <= 3))
            .sum(),
        (0..DISPLAY_LIMIT)
            .filter(|&n| reachable_nums[n as usize].is_some())
            .sum(),
    )
}

#[derive(Clone, Copy, Debug)]
enum Key {
    Backspace,
    Digit(u64),
    Div(u64),
    Multiply(u64),
    Octal,
    Replace(u64, u64),
}

impl Key {
    fn press(self, n: u64) -> u64 {
        let res = match self {
            Key::Backspace => n / 10,
            Key::Digit(d) => n * 10 + d,
            Key::Div(div_by) => n / div_by,
            Key::Multiply(coeff) => n * coeff,
            Key::Octal => to_octal(n),
            Key::Replace(from, to) => {
                let (mut res, mut coeff) = (0, 1);
                let mut n = n;
                loop {
                    let mut d = n % 10;
                    if d == from {
                        d = to;
                    }
                    res += coeff * d;
                    n /= 10;
                    coeff *= 10;
                    if n == 0 {
                        break;
                    }
                }
                res
            }
        };
        if res < DISPLAY_LIMIT {
            res
        } else {
            n
        }
    }
}
#[derive(Debug)]
struct ParseKeydErr;

impl FromStr for Key {
    type Err = ParseKeydErr;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let inner = s
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
            .unwrap();
        let parse_num = |text: &str| text.parse::<u64>().unwrap();

        let res = match inner {
            "oct" => Key::Octal,
            "bksp" => Key::Backspace,
            _ => {
                if let Some(c) = inner.strip_prefix('*') {
                    Key::Multiply(parse_num(c))
                } else if let Some(c) = inner.strip_prefix('/') {
                    Key::Div(parse_num(c))
                } else if let Some((from, to)) = inner.split_once("->") {
                    Key::Replace(parse_num(from), parse_num(to))
                } else {
                    Key::Digit(parse_num(inner))
                }
            }
        };
        Ok(res)
    }
}

// We'll assume we will only receive n's whose octal representation is small enough to fit in a u64
fn to_octal(n: u64) -> u64 {
    let init_mastk_offset = ((n.leading_zeros() - 1) / 3) * 3;
    let mut mask = U64_MASK >> init_mastk_offset;

    let mut octal = 0;
    while mask != 0 {
        let digit = (n & mask) >> mask.trailing_zeros();
        octal = octal * 10 + digit;
        mask >>= 3;
    }
    octal
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_octal() {
        let test_cases = [
            (0, 0),
            (8, 10),
            (257, 401),
            (1024, 2000),
            (123, 173),
            (173, 255),
        ];

        for (input, expected) in test_cases {
            assert_eq!(to_octal(input), expected, "input: '{input}'");
        }
    }

    #[test]
    fn test_count_nums() {
        let keys = vec![
            Key::Digit(9),
            Key::Multiply(9),
            Key::Div(2),
            Key::Replace(1, 9),
            Key::Octal,
            Key::Backspace,
        ];
        assert_eq!(count_nums(&keys), (4268, 35332647));
    }
}
