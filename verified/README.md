# Proved programs

`turns` turns a Rubik's cube one turn at a time and four at a time with a table, each byte by byte and with vectors, and proves that all four give the same. `race` times them. What it cost and what isn't proved is in [the finding about the table](../findings/2026-12-22-proved-shortcut-equals-the-simple-version.md) and in [the one about vectors](../findings/2026-12-22-safe-vectors-match-intrinsics.md).

- `turns/src/lib.rt`: the program, with its contracts.
- `turns/specs/Lib.antt`: what a turn is, and what doing a list of them one by one gives.
- `turns/proofs/`: `Group.antt` has the mathematics, `Steps.antt` lemmas about lists, `Wide.antt` lemmas about lanes, `Invariants.antt` the loops, and `Lib.antt` the answers.
- `race/race.rs`: the same code without contracts, for rustc and for Rattle's Rust dialect. `race_unsafe.rs` reads with no checks. `race_at_once.rs` builds each array at once and not in a loop.
- `race/race_simd.rs`: the vector version without contracts. `race_vectors.rs` is the same for rustc, with `core::arch`.

To build it, put the path of your checkout of Rattle in `MODULE.bazel` and run `bazel build //turns //race`. A build that passes has checked the proofs. It took us 195 s, with the standard library.
