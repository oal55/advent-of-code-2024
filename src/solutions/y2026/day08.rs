use crate::common::io::read_file;

#[derive(Debug)]
struct Parameters {
    seed: Vec<u8>,
    pwd_start: usize,
    pwd_length: usize,
}

pub fn run(file_path: &str) -> (String, String) {
    const PART_2_OFFSET: usize = 100_000_000_000_000;
    let input_text = read_file(file_path);
    let params = parse_params(&input_text);

    let p1 = get_password(&params.seed, params.pwd_start, params.pwd_length);
    let p2 = get_password(&params.seed, params.pwd_start + PART_2_OFFSET, params.pwd_length);

    (p1, p2)
}

fn get_password(seed: &[u8], pwd_start: usize, pwd_length: usize) -> String {
    let bytes = (pwd_start..pwd_start + pwd_length).map(|i| byte_at(seed, i)).collect();
    String::from_utf8(bytes).unwrap()
}

fn byte_at(seed: &[u8], mut i_read: usize) -> u8 {
    // i_read is 1-indexed.
    while i_read > seed.len() {
        let num_gened = i_read - seed.len();
        let step_no = fancy_root(num_gened);
        let step_no_write_end = step_no * (step_no + 1) / 2;

        i_read = step_no + (step_no_write_end - num_gened);
    }
    seed[i_read - 1]
}

fn parse_params(input_text: &str) -> Parameters {
    let mut lines = input_text.lines();
    let mut field = |prefix: &str| lines.next().unwrap().strip_prefix(prefix).unwrap();

    let seed = field("Seed: ").as_bytes().to_vec();
    let pwd_start = field("Password start: ").parse().unwrap();
    let pwd_length = field("Password length: ").parse().unwrap();

    Parameters { seed, pwd_start, pwd_length }
}

// We're looking for the smallest integer n
// such that the following holds:
//
// n * (n+1) /2 >= K
//
// 4*2*K <=  n * (n+1) * 4
// 4*2*K + 1 <= 4n^2 + 4n + 1
//             (2n+1)^2
//
// 1 - 1
// 2 - 2 3
// 3 - 4 5 6
// 4 - 7 8 9 10
// 5 - 11 12 13 14 15
// 6 - 16 17 18 19 20 21
// 7 - 22 23 24 25 26 27 28
// 8 - 29 30 31 32 33 34 35 36
// 9 - 37 38 39 40 41 42 43 44 45
// A - 46 47 48 49 50 51 52 53 54 55
// B - 56 57 58 59 60 61 62 63 64 65 66
// C - 67 ..............................
fn fancy_root(k: usize) -> usize {
    ((8 * k).isqrt() - 1) / 2 + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fancy_sqrt() {
        let test_cases = [(1, 1), (6, 16), (6, 20), (6, 21), (10, 55), (3, 4)];
        for (expected, sum) in test_cases {
            assert_eq!(expected, fancy_root(sum), "sum: {sum}");
        }
    }

    #[test]
    fn test_get_char_odd_length_seed() {
        let seed = [1, 2, 3, 4, 5];
        // 12345|1|32|543|3154|52315|345231|1334523|45133452|254513345|1325451334|35132545133
        let test_cases = [(6, 1), (9, 5), (10, 4), (32, 2), (60, 4), (63, 1), (67, 4)];
        for (index, expected) in test_cases {
            assert_eq!(byte_at(&seed, index), expected, "index: {index}");
        }
    }

    #[test]
    fn test_get_char_even_length_seed() {
        let seed = [1, 2, 3, 4];
        // 1234|1|32|143|2314
        let test_cases = [(5, 1), (6, 3), (7, 2), (8, 1), (11, 2), (12, 3), (13, 1), (14, 4)];
        for (index, expected) in test_cases {
            assert_eq!(byte_at(&seed, index), expected, "index: {index}");
        }
    }
}
