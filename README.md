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
