Notes etc


## Qs
- Can I iterate on primitive containers and get values instead of references?
- Ways to throw, error out more elegantly (than `std::process::exit(1)` and eprintln 🫠?
- Why did we need lifetime annotators for Day 2?
- Does conditionally iterating reverse suck, or am I having skill issues?
- How do ovnership / copying shenanigans work for function return values?

## Add
- [ ] Something that downloads input files if they're not already saved
- [x] The run function in main should probably be able to consume generic "runnable" functions (as upcoming days' results could have different types).
- [ ] Some sort of testing
- [x] Ability to consume custom input files (instead of run functions opinionatedly reading dayXX.txt files)
- [ ] Own Fx-style hasher, if a day ever gets bottlenecked on HashMap/HashSet (std uses SipHash: DoS-resistant but slow; Fx benched 2.5-4x faster on u64, (i32,i32) and &str keys)
  - `struct FxHasher { hash: u64 }` implementing `std::hash::Hasher`: `finish` returns hash, `write(&[u8])` eats 8-byte chunks + leftover bytes
  - per word: `hash = (hash.rotate_left(5) ^ word).wrapping_mul(0x517cc1b727220a95)`
  - override `write_u64` / `write_u32` / `write_usize` too, otherwise ints go through the byte path and lose most of the speedup
  - plug in: `type FastHashMap<K, V> = HashMap<K, V, BuildHasherDefault<FxHasher>>;` (create with `::default()`, `::new()` only exists for std's hasher)
  - check: same answers, compare medians over many runs in one process (single-shot timings are noisy)
  - things to look at: why `wrapping_mul`, how `#[derive(Hash)]` feeds bytes in, why `str` hashing appends a `0xff` byte

## Improve common/
### `Grid` (src/common/grid.rs)
- [ ] Put trait bounds on the methods that need them, not on the whole impl block
  - bare `impl<T> Grid<T>` for `get` / `get_mut` / `set` / `contains` / `points` / `get_nicely` / `new_from_cells` / `find_func` / `enumerate_iter` (right now a Grid of a non-`PartialEq` struct can't even call `get`)
  - `where T: PartialEq` on `find` / `find_single` only
  - `where T: Clone` on `new_filled` (`vec![val; n]` needs it). Or a separate `impl<T: Clone> Grid<T>` block once several methods share the bound, like std's `Vec::resize`
- [ ] `GridIterator` bounds: `PartialEq + Clone + Copy` -> `Copy` (`Copy` implies `Clone`, `PartialEq` isn't needed after the split)
- [ ] `new_filled`: use the `num_rows` / `num_cols` args directly. Recomputing them from `cells` panics on `cells[0]` when `num_rows == 0`
- [ ] `find_func`: take `impl Fn(&T) -> bool` instead of `fn(&T) -> bool`, so closures that capture variables work
- [ ] Take `Point` by value instead of `&Point` (it's an 8-byte `Copy` type). Touches every day that uses Grid
- [ ] `impl Index<Point>` / `IndexMut<Point>` so `grid[p]` works. Then `get` can return `Option` like std does, replacing `get_nicely` (also touches callers)
- [ ] Perf (1s budget): store a flat `Vec<T>` and index with `i * num_cols + j` instead of `Vec<Vec<T>>`. That's one allocation and one pointer hop per lookup instead of two

### `Point` (src/common/point.rs)
- [ ] Take `self` instead of `&self` / `&Self` (`step`, `times`, `div`, `d_manhattan`, `rotated_*`), since it's `Copy`
- [ ] `step` duplicates `Add`. `times` / `div` could be `Mul<i32>` / `Div<i32>` impls
- [ ] `neighbors()` can be `Direction::ORTHOGONAL_DIRS.map(|d| self + d)`

### `io` (src/common/io.rs)
- [ ] Add a `Vec<Vec<u8>>` reader (`line.as_bytes()`) alongside `read_file_as_2d_chars`. Inputs are ASCII, and a `char` takes 4 bytes where a `u8` takes 1
