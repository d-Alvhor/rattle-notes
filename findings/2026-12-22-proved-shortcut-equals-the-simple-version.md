---
title: "Works well: we proved that a shortcut gives the same as the simple version, with 609 lines of specs and proofs"
kind: soundness
impact: high
status: observed
upstream: partly documented
found: 2026-12-22
---

## What happens

[`verified/turns`](../verified/turns) turns a Rubik's cube in two ways. `play` does one turn at a time. `play_by_words` takes four at a time from a table with the product of each of the 1,296 words of four turns. Both have the same contract, so the build itself checks that they agree, for every list of turns:

```
ensures { result ≡ specs.play moves.now specs.home }
```

The program has since got [a version with vectors](2026-12-22-safe-vectors-match-intrinsics.md), which isn't counted here.

The mathematics behind it is that composing cubes is associative. That is one lemma in [`Group.antt`](../verified/turns/proofs/Group.antt).

| What it took | |
|---|---|
| The program, with its contracts | 157 lines |
| The spec | 86 lines |
| Proofs | 523 lines |
| Goals that needed an answer by hand | 10 |
| Building with proofs after an edit | 3 to 16 s |

Lines are neither blank nor comments. The default tactic proved every index in bounds, every sum without overflow, and that every loop ends.

The table makes the proved program 3.9 times as fast: 45.2 ms against 178.4 ms for 10 million turns, medians of 7 ([raw output](../bench/raw/2026-12-22-table-of-words-race.txt)).

## Does it refuse bugs?

We made ten edits, one at a time ([raw output](../bench/raw/2026-12-22-table-of-words-planted.txt)):

- **Seven bugs, all refused:** a wrong entry in a turn, two wrong digits of the word, a wrong modulus, a wrong source, the product the wrong way round, and the last turn left out.
- **Two harmless edits, both accepted.**
- **One edit that we took for a bug, accepted.** `> 4` in place of `>= 4` leaves the last four turns to the loop that does them one by one. The result is the same, so Rattle was right and we were wrong.

One of the seven was refused for a weak reason. With the wrong source, the proof names a fact that no longer exists, as in [this card](2026-12-22-edit-renames-facts-in-proofs.md).

## What confused us

- `some` is a constructor, so it can't name a variable in a pattern.
- In a loop's measure, a reference has no `.now`, but what it points to does.
- `omega` doesn't choose implicit arguments. Stating the equation in a `let` with its type gets round that.
- A `pub ruleset` needs members that are `pub` too, and `Instant::now()` needs `#[unconfined]` on `main`. Both errors say so.

## What is not proved

- **That the six turns are those of a real cube.** The numbers in the spec and in the program come from one script, which took them from [`bench.rs`](../bench/bench.rs). What is proved is that both versions agree with doing those six turns one by one.
- **That it is fast.** See [the comparison with Rust](2026-12-22-unread-stores-stay-in-loops.md), where rustc's code is faster.
