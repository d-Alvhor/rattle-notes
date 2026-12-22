# Rattle field notes

What we find while building real programs in [Rattle](https://github.com/anthropics/rattle), Anthropic's Rust-like language with proofs down to the x86 bytes: what works, what breaks, and what we would improve. Every finding says how it was checked.

This is independent work, with no connection to Anthropic. Rattle is a research preview that isn't maintained and doesn't accept contributions, so these are notes and not a list of demands. AI agents (Claude Code) do most of the measuring and writing.

All of it is about commit `3237c1496`, the first release.

## What works well

- **Debug builds are fast.** 24 ms for a 291-line file, against 198 ms for rustc. At O3 it is 159 ms against 333 ms. Neither includes proofs.
- **Rust code mostly just compiles.** The same `bench.rs`, with `Vec`, `HashMap`, sorting and floats, builds with both compilers without a change.
- **The code is as fast as LLVM's on most of our tests.** See below.
- **Proofs don't cost run time, and basic ones are free.** The benchmark proves its memory safety with no annotations. That took 14 s with the library already checked. The proved program runs about as fast as the unproved one.
- **The proofs catch real mistakes.** We planted 16 bugs in a referee for Rubik's cube solutions that has full contracts, and the build refused all 16. Each one was refused [at the place that the bug breaks](findings/2026-12-22-planted-bugs-refused-for-the-right-reason.md). For 15 of them, a harmless edit in the same place builds. We now have 97 planted bugs in five crates, and [all 97 are refused](bench/raw/2026-12-22-planted-bugs-97.txt). Not at first: 11 of them put the same mistake in the code and in every definition, and 9 of those got through until we added worked examples.

## Findings

<!-- findings -->
| Finding | Kind | Impact | Status | In Rattle's docs? |
|---|---|---|---|---|
| [A proved build doesn't say what it proved](findings/2026-12-22-build-does-not-say-what-was-proved.md) | diagnostics | high | reproduced | Yes |
| [Compiling one file without Bazel takes a command with 16 arguments](findings/2026-12-22-build-command-without-bazel.md) | ergonomics | high | reproduced | Yes |
| [There is no official prebuilt compiler, so the first hello world takes hours](findings/2026-12-22-no-prebuilt-compiler.md) | install | high | reproduced | Yes |
| ["Works well: proved vector code with no `unsafe` is as fast as Rust's intrinsics"](findings/2026-12-22-safe-vectors-match-intrinsics.md) | performance | high | reproduced | Partly |
| [In a contract's pattern, a name that isn't a constructor can match everything, but the build refuses the usual cases](findings/2026-12-22-name-in-pattern-matches-everything.md) | soundness | high | reproduced | Yes |
| ["Works well: 16 planted bugs were refused, each at the place that the bug breaks"](findings/2026-12-22-planted-bugs-refused-for-the-right-reason.md) | soundness | high | observed | Yes |
| ["Works well: we proved that a shortcut gives the same as the simple version, with 609 lines of specs and proofs"](findings/2026-12-22-proved-shortcut-equals-the-simple-version.md) | soundness | high | observed | Partly |
| ["Works well: most errors say exactly what to write instead"](findings/2026-12-22-errors-say-what-to-write.md) | diagnostics | medium | observed | Partly |
| ["On a long text built piece by piece, `grind` proves the right program but gives up on a wrong one, and `rw` with `simp` names the wrong byte"](findings/2026-12-22-grind-gives-up-on-a-wrong-program.md) | diagnostics | medium | observed | Not found |
| [A library builds with a false contract, and nothing in the output says that it assumed one](findings/2026-12-22-library-builds-with-a-false-extern-contract.md) | diagnostics | medium | reproduced | Yes |
| ["`f64` has no method `sqrt`" is the error for a float whose type is ambiguous](findings/2026-12-22-misleading-error-on-ambiguous-float.md) | diagnostics | medium | reproduced | Not found |
| [An error inside a proof gives the file and line, but not the name of the lemma](findings/2026-12-22-proof-errors-do-not-name-the-lemma.md) | diagnostics | medium | observed | Not found |
| [A `.rt` file that no `mod` names is left out without a word, while an `.antt` file is refused](findings/2026-12-22-unnamed-rt-file-is-left-out-silently.md) | diagnostics | medium | reproduced | Not found |
| [HashMap's default hasher has a fixed seed, and only the library's README says so](findings/2026-12-22-hashmap-default-hasher.md) | docs | medium | reproduced | Partly |
| ["Works well: with the loop invariants given, the default tactic proved 8 of 12 functions alone"](findings/2026-12-22-default-tactic-proves-most-goals.md) | ergonomics | medium | observed | Partly |
| [A clause that follows from another one is proved again at every return](findings/2026-12-22-derived-clause-proved-again-at-each-return.md) | ergonomics | medium | observed | Not found |
| [A small edit to the program renames the facts that proofs use, and that can look like a caught bug](findings/2026-12-22-edit-renames-facts-in-proofs.md) | ergonomics | medium | observed | Partly |
| [Writing a result through io::stdout() succeeds when standard output is closed](findings/2026-12-22-stdout-reports-success-when-closed.md) | ergonomics | medium | reproduced | Partly |
| [O3 can use a profile of your program, but there is no tool to make one](findings/2026-12-22-no-tool-to-make-a-profile.md) | missing | medium | observed | Yes |
| [O3 does not carry a constant argument into a recursive function](findings/2026-12-22-constant-not-propagated-through-recursion.md) | performance | medium | reproduced | Not found |
| [In a loop over f64x4 values, much of the arithmetic is done in 128-bit halves](findings/2026-12-22-four-lane-floats-split-in-halves.md) | performance | medium | observed | Not found |
| [O3 left four independent random number generators scalar, and rustc put them in one vector](findings/2026-12-22-independent-streams-not-put-in-one-vector.md) | performance | medium | observed | Partly |
| ["Works well: a trial takes seconds, so a proof can grow in small steps"](findings/2026-12-22-small-proof-steps-are-fast.md) | performance | medium | observed | Yes |
| [An array longer than 8 bytes that a loop fills by index is written to the stack, though nothing reads it there](findings/2026-12-22-unread-stores-stay-in-loops.md) | performance | medium | reproduced | Not found |
| ["Works well: we proved that a contract leaves only one possible result"](findings/2026-12-22-contract-that-leaves-one-result.md) | soundness | medium | observed | Partly |
| [Nothing warns you when a verified program runs on a kernel outside the model](findings/2026-12-22-kernel-outside-the-model.md) | soundness | medium | observed | Yes |
| [With `proved = False`, the Bazel build passes without saying that it checked no proof](findings/2026-12-22-proved-false-builds-without-a-note.md) | diagnostics | low | reproduced | Partly |
| [Sharing lemmas and naming constructors across crates has rules you find by failing](findings/2026-12-22-lemmas-and-names-across-crates.md) | ergonomics | low | observed | Partly |
| [The bootstrap needs GNU tools but doesn't check for them, and Ubuntu 26.04 doesn't use GNU's by default](findings/2026-12-22-bootstrap-does-not-check-tools.md) | install | low | open question | Partly |
<!-- /findings -->

**Status.** *Reproduced*: the card has steps, and we ran them. *Observed*: it happened while working, and hasn't been isolated. *Open question*: we don't know yet.

## Measurements

Median of 7 runs in milliseconds, on one core of a Ryzen 7 7800X3D under WSL2. Lower is better.

| Test | Rattle O3 | rustc O3 | gcc O3 |
|---|---|---|---|
| Sieve of primes up to 50 million | 108 | 107 | **101** |
| 768×768 matrix product | 58 | 58 | **55** |
| 30 million Rubik's cube turns | **468** | 561 | 473 |
| 14 queens (recursion) | 129 | 116 | **110** |
| Sort 5 million numbers | **83** | 87 | |
| 10 million `HashMap` updates, `RandomState` in both | **264** | 274 | |
| `nbody`, 5 million steps | 244 | **236** | 248 |
| `spectral`, n = 2000 | 169 | 163 | **157** |

On average (geometric mean), Rattle takes 0.99 of Rust's time over the eight tests, and 1.06 of C's over the six that have a C version. That is a tie with Rust. They are within 5% of each other in six of the eight. Differences that small are noise here. The two that differ are the cube, where Rattle is 20% faster, and the queens, where Rust is 11% faster [for a reason that we found](findings/2026-12-22-constant-not-propagated-through-recursion.md).

**Limits.** These are small programs with one thread, on one processor, and other work was running on the machine. Rust has its overflow checks off, as in a normal release build, and Rattle has them on. The programs in this table were compiled without proofs. rustc was 1.100.1 and gcc 15.2.0, all for x86-64-v3.

To repeat them, run `RATTLE_HOME=/path/to/rattle/rattle bench/run.sh > out.txt`, and then `bench/summary.py out.txt`. The raw output is in [`bench/raw`](bench/raw).

### The same results with better mathematics

[`bench/math.rs`](bench/math.rs) computes the same eight answers with better algorithms and explicit vectors. Median of 7 runs, in milliseconds:

| Test | Idea | Rattle, before | Rattle, after | Rust, after |
|---|---|---|---|---|
| Sieve | Only odd numbers, a repeating pattern for the multiples of 3 to 13, and blocks that fit in the first-level cache | 108 | 8.9 | 8.2 |
| Matrix product | Every number is an integer below 2^53, where floats are exact, so the sums can go in any order | 55 | 25 | 26 |
| Cube turns | Turns form a group. So four turns are applied as one, and four parts of the sequence go side by side | 470 | 22 | 24 |
| 14 queens | The board's 8 symmetries: find one solution of each family, and count how many it stands for | 128 | 31 | 32 |
| Sort | Counting digits instead of comparing. It gained nothing | 80 | 82 | 91 |
| Map updates | The keys are below a million, so an array is enough. This no longer tests a `HashMap` | 267 | 10.8 | 11.7 |
| `nbody` | The ten distances of a step don't depend on each other, so their roots go side by side | 245 | 143 | 117 |
| `spectral` | Each matrix element serves for two products, so there are half as many divisions | 165 | 33 | 34 |

On average the programs became 5.1 times as fast in Rattle and 5.3 times in Rust. Without the map, which now tests something else, it is 4.1 and 4.3 times.

**So better mathematics makes the programs much faster, but it doesn't make Rattle faster than Rust.** The mean ratio was 0.99, and from 0.99 to 1.04 in three runs on a busier machine. That is still a tie. The one clear loss is `nbody`, where Rattle takes about 1.2 times as long, and [splits much of the vector arithmetic in halves](findings/2026-12-22-four-lane-floats-split-in-halves.md). In the cube, Rattle was 1.5 times as slow until we [put four generators in one vector by hand](findings/2026-12-22-independent-streams-not-put-in-one-vector.md).

Rattle builds this code, with its explicit vectors, without a nightly compiler. For Rust it takes a nightly, and one intrinsic in `unsafe` for the byte shuffle. The code also passed Rattle's proofs of memory safety with no annotations, in 15 s with the library already checked. The proved program [runs as fast](bench/raw/2026-12-22-math-proved.txt) as the unproved one.

Nothing else was running on the machine this time ([raw output](bench/raw/2026-12-22-math-quiet.txt)). To repeat it, use [`bench/math.sh`](bench/math.sh) in the same way as `run.sh`.

### Other people's measurements

Other people have measured it too, with other programs and other results. [iiviie](https://github.com/iiviie/rattle-vs-rust) gets 0.79 of Rust's time over 21 programs, and 0.95 over the 13 that mostly compute. In [CS21B043](https://github.com/CS21B043/rattle-bench)'s eight comparisons, Rattle takes from 1.01 to 8.4 times as long, and overflow checks explain the worst one. See also [weklund](https://github.com/weklund/rattle-bench), [ngmisl](https://github.com/ngmisl/rattle-vs-rust) and [Rumen Dimov](https://dev.to/rumendimov/rattle-vs-rust-i-spent-4h-43m-compiling-anthropics-new-ai-programming-language-7fd).

## Adding a finding

Copy [`TEMPLATE.md`](TEMPLATE.md) to `findings/DATE-short-name.md`, and run `tools/index.py`.

## License

Copyright 2026 d-Alvhor. Notes and code are under the [Apache License 2.0](LICENSE), the same as Rattle.
