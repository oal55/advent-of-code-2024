use crate::common::io::read_file;

pub fn run(file_path: &str) -> (u64, u64) {
    let lines = read_file(file_path)
        .lines()
        .map(|l| l.to_string())
        .collect::<Vec<_>>();

    let fi = lines.iter().map(|line| make_num(line, 2)).sum();
    let se = lines.iter().map(|line| make_num(line, 12)).sum();

    (fi, se)
}

fn make_num(line: &str, num_digits_to_pick: usize) -> u64 {
    let digits = line
        .chars()
        .map(|c| c.to_digit(10).unwrap() as u64)
        .collect::<Vec<_>>();
    let mut res = 0;

    let mut lo = 0;
    let mut hi = digits.len() - num_digits_to_pick + 1;

    // print!("line: {line} -- ");
    for _ in 0..num_digits_to_pick {
        let (i_max, num) = find_max_i(&digits[lo..hi]);

        res = res * 10 + num;
        hi += 1;
        lo += i_max + 1;
    }
    // println!("res: {res}");
    res
}

fn find_max_i(nums: &[u64]) -> (usize, u64) {
    let (mut i_max, mut max_num) = (0, nums[0]);
    for (i, &num) in nums.iter().enumerate() {
        if num > max_num {
            max_num = num;
            i_max = i;
        }
    }
    (i_max, max_num)
}
