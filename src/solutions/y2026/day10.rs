use std::{
    collections::{HashSet, VecDeque},
    hash::{BuildHasherDefault, Hasher},
};

use crate::common::{io::read_file, Direction, Grid};

pub fn run(file_path: &str) -> (u64, u64) {
    let input_text = read_file(file_path);

    input_text
        .split("\n\n")
        .map(solve_stanza)
        .fold((1u64, 1u64), |acc, res| (acc.0 * res.0, acc.1 * res.1))
}

fn solve_stanza(stanza: &str) -> (u64, u64) {
    let charz = stanza.lines().map(|line| line.chars().collect()).collect();
    let grid = Grid::new_from_cells(charz);
    let next: [Vec<u16>; 4] = Direction::ORTHOGONAL_DIRS.map(|d| {
        grid.points()
            .map(|p| {
                let q = p + d;
                if grid.contains(&q) && grid.get(&q) != &'#' {
                    grid.flat_idx(q) as u16
                } else {
                    grid.flat_idx(p) as u16
                }
            })
            .collect()
    });

    let shelters: Vec<usize> = grid.find(&'S').iter().map(|&p| grid.flat_idx(p)).collect();
    let init_bots: Vec<u16> = grid.find(&'@').iter().map(|&p| grid.flat_idx(p) as u16).collect();
    let distances = get_distances_from_shelters(&next, &shelters);
    let p1 = init_bots.iter().map(|&p| distances[p as usize] as u64).sum();
    let p2 = calc_broadcast(&next, &distances, &init_bots);
    (p1, p2)
}

#[derive(Clone, Copy)]
struct IdShenanigans {
    bit_size: usize,
    mask: u128,
    num_bots: usize,
}

impl IdShenanigans {
    fn new(num_cells: usize, num_bots: usize) -> Self {
        let bit_size = ((num_cells - 1).ilog2() + 1) as usize;
        IdShenanigans { bit_size, mask: (1u128 << bit_size) - 1, num_bots }
    }

    fn pack(&self, bots: impl Iterator<Item = u16>) -> u128 {
        bots.enumerate().fold(0, |acc, (i_bot, pos)| acc | (pos as u128) << (i_bot * self.bit_size))
    }

    fn unpack(self, packed: u128) -> impl Iterator<Item = usize> {
        (0..self.num_bots).map(move |k| ((packed >> (k * self.bit_size)) & self.mask) as usize)
    }
}

fn calc_broadcast(next: &[Vec<u16>; 4], dist: &[u16], init_bots: &[u16]) -> u64 {
    let state = IdShenanigans::new(dist.len(), init_bots.len());
    let heuristic = |s: u128| state.unpack(s).map(|p| dist[p]).max().unwrap();

    let packed_s0 = state.pack(init_bots.iter().copied());
    let h0 = heuristic(packed_s0);
    let mut seen = NiceHashSet::default();

    let mut buckets: [Vec<(u128, u16)>; 3] = Default::default();
    let mut f = h0 as usize;
    buckets[f % 3].push((packed_s0, 0));

    loop {
        let Some((bots, g)) = buckets[f % 3].pop() else {
            if buckets.iter().all(Vec::is_empty) {
                panic!("We can't broadcast ourselves into a shelter");
            }
            f += 1;
            continue;
        };
        if !seen.insert(bots) {
            continue;
        }

        // meaning h is zero
        if f == g as usize {
            return f as u64;
        }
        let next_g = g + 1;
        for table in next {
            let next_bots = state.pack(state.unpack(bots).map(|pos| table[pos]));
            if next_bots == bots || seen.contains(&next_bots) {
                continue;
            }
            let next_f = (heuristic(next_bots) + next_g) as usize;
            buckets[next_f % 3].push((next_bots, next_g));
        }
    }
}

fn get_distances_from_shelters(next: &[Vec<u16>; 4], shelters: &[usize]) -> Vec<u16> {
    let mut distances = vec![u16::MAX; next[0].len()];
    for &s in shelters {
        distances[s] = 0;
    }

    let mut q = VecDeque::from(shelters.to_vec());
    while let Some(cur) = q.pop_front() {
        let next_dist = distances[cur] + 1;
        for table in next {
            let neighbor = table[cur] as usize;
            if distances[neighbor] == u16::MAX {
                distances[neighbor] = next_dist;
                q.push_back(neighbor);
            }
        }
    }
    distances
}

type NiceHashSet<T> = HashSet<T, BuildHasherDefault<FxHasher>>;
// type FxHashMap<K, V> = HashMap<K, V, BuildHasherDefault<FxHasher>>;

#[derive(Default)]
struct FxHasher {
    hash: u64,
}

impl Hasher for FxHasher {
    fn finish(&self) -> u64 {
        self.hash.rotate_left(26)
    }

    fn write(&mut self, bytes: &[u8]) {
        self.write_usize(bytes.len());
        let (chunks, remainder) = bytes.as_chunks::<8>();
        for chunk in chunks {
            self.write_u64(u64::from_ne_bytes(*chunk));
        }

        if !remainder.is_empty() {
            let mut pad = [0u8; 8];
            pad[..remainder.len()].copy_from_slice(remainder);
            self.write_u64(u64::from_ne_bytes(pad));
        }
    }

    fn write_u8(&mut self, i: u8) {
        self.write_u64(i as u64)
    }

    fn write_u16(&mut self, i: u16) {
        self.write_u64(i as u64)
    }

    fn write_u32(&mut self, i: u32) {
        self.write_u64(i as u64)
    }

    fn write_u64(&mut self, i: u64) {
        self.hash = (self.hash.rotate_left(5) ^ i).wrapping_mul(0x517cc1b727220a95);
    }

    fn write_u128(&mut self, i: u128) {
        self.write_u64(i as u64);
        self.write_u64((i >> 64) as u64);
    }

    fn write_usize(&mut self, i: usize) {
        self.write_u64(i as u64);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_id_shenanigans() {
        let state = IdShenanigans::new(30, 4);

        let positions = [5u16, 10, 15, 27];

        let packed = state.pack(positions.iter().copied());

        let unpacked = state.unpack(packed).map(|p| p as u16).collect::<Vec<_>>();
        assert_eq!(unpacked, positions);
    }

    #[test]
    fn test_fi() {
        let lines = [
            "###################",
            "#@#...#@....#@....#",
            "#.#.#.#.###.#.#####",
            "#...#.#.#.#.#.#...#",
            "#.#####.#.#.#.#.#.#",
            "#....S#...#S#...#S#",
            "###################",
        ];
        let (p1, p2) = solve_stanza(&lines.join("\n"));
        assert_eq!(p1, 28);
        assert_eq!(p2, 21);
    }

    #[test]
    fn test_se() {
        let lines = [
            "#########################",
            "#@..#.#@....#@..#.#@....#",
            "#.###.#.#####.#.#.#####.#",
            "#.....#.#...#.#.#.#.#...#",
            "#####.#.#.###.###.#.#.###",
            "#....S#....S#....S#....S#",
            "#########################",
        ];
        let (p1, p2) = solve_stanza(&lines.join("\n"));
        assert_eq!(p1, 36);
        assert_eq!(p2, 16);
    }

    #[test]
    fn test_thi() {
        let lines = [
            "#########################",
            "#@..#...#@....#.#@......#",
            "#.#.#.#.#.#####.#.#.#####",
            "#.#...#.#.#.....#.#.....#",
            "#.#######.#.###.#.#####.#",
            "#...#...#.#...#.#.#...#.#",
            "#.#.#.###.###.#.#.###.#.#",
            "#.#....S#.....#S#...#..S#",
            "#########################",
        ];

        let (p1, p2) = solve_stanza(&lines.join("\n"));
        assert_eq!(p1, 48);
        assert_eq!(p2, 34);
    }
}
