use crate::common::io::read_file;

pub fn run(file_path: &str) -> (usize, usize) {
    let input_text = read_file(file_path);

    let part_1 = input_text.lines().map(|l| shortest(l.as_bytes())).sum();

    let part_2 = shortest(input_text.lines().collect::<String>().as_bytes());

    (part_1, part_2)
}

fn shortest(text: &[u8]) -> usize {
    (1..=text.len())
        .into_iter()
        .find(|i| is_repeating(text, *i))
        .unwrap_or(text.len())
}

fn is_repeating(text: &[u8], n: usize) -> bool {
    (0..n).all(|i_start| {
        let mut known = text[i_start..].iter().step_by(n).filter(|c| **c != b'?');
        known.next().is_none_or(|r| known.all(|c| c == r))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_1_examples() {
        let test_cases = [
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("o??v???y", 5),
            ("??b?????", 1),
            ("????????", 1),
        ];

        for (input, expected) in test_cases {
            assert_eq!(shortest(input.as_bytes()), expected, "input: '{input}'");
        }
    }
}
