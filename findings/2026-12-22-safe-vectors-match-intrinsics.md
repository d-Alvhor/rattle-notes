---
title: "Works well: proved vector code with no `unsafe` is as fast as Rust's intrinsics"
kind: performance
impact: high
status: reproduced
upstream: partly documented
found: 2026-12-22
---

## What happens

Our [proved cube program](../verified/turns/src/lib.rt) now also turns the cube with `std::simd`: four `u8x16` hold the pieces, `swizzle_dyn` moves them all at once, and `simd_min` does the `% 3` and `% 2`. The contract is the same as before: the result is what the spec gives, turn by turn. There is no `unsafe`.

10 million turns, medians of 11 runs in ms, all with the same final cube ([raw output](../bench/raw/2026-12-22-vectors-duel.txt)):

| | One by one | Four at a time |
|---|---|---|
| Rattle O3, vectors, proved | **11.9** | **3.1** |
| rustc O3, the same vectors with `core::arch` | 11.8 | 3.0 |
| rustc O3, the same `std::simd` code, unstable there | 206.7 | 57.5 |
| rustc O3, byte by byte, safe | 122.8 | 40.4 |
| rustc O3, byte by byte, `unsafe` reads with no checks | 111.4 | 33.6 |
| Rattle O3, byte by byte, proved | 178.5 | 44.9 |

So this isn't faster than the best Rust that we could write. It is level with it, and about ten times faster than the plain safe code. Three things differ:

- **What you have to trust.** rustc accepts most intrinsics in safe code now, inside a function marked with `#[target_feature]`. Our [Rust version](../verified/race/race_vectors.rs) still needs `unsafe` in five places: to load, to store, and for each call from `main` to a marked function. Nothing checks there that the lanes are the right ones. In Rattle, the proof does.
- **`std::simd` works out of the box.** In rustc it is unstable. Its `swizzle_dyn` also goes byte by byte here, since [its code is chosen when the standard library is built](https://doc.rust-lang.org/std/simd/struct.Simd.html#method.swizzle_dyn). Rust's docs suggest `-Zbuild-std`, which we haven't tried, so the third row says nothing about what rustc could do with this source.
- **No index checks.** rustc's loop compares each move with 6 before it reads the array of turns. Rattle's proved loop doesn't.

## How to reproduce

Put the path of your checkout of Rattle in [`verified/MODULE.bazel`](../verified/MODULE.bazel), and there:

```
bazel build //turns //race
bazel-bin/race/race
```

This took us 195 s, with the standard library and all proofs. The commands for rustc are in the raw output.

## What the proof cost

| | Before | With vectors |
|---|---|---|
| The program, with its contracts | 157 lines | 272 lines |
| The spec | 86 lines | 102 lines |
| Proofs | 523 lines | 902 lines |

The contracts of `Simd` speak of lists of lanes, so the vector code could be compared with the spec that we already had. The mathematics didn't change. New are [the lemmas about lanes](../verified/turns/proofs/Wide.antt): that the lesser of `x + t` and `x + t - m` in a `u8` is `(x + t) % m`, which `omega` proves alone for `m` = 2 and 3, and that the lanes past the last piece don't matter.

We planted ten bugs, one at a time: a wrong modulus, `simd_max` for `simd_min`, swapped operands, a wrong table entry, and so on. All ten were refused, and two harmless copies were accepted ([raw output](../bench/raw/2026-12-22-vectors-planted.txt)). One of them, `simd_max`, was refused for a weak reason: the proof names a fact that no longer exists, as in [this card](2026-12-22-edit-renames-facts-in-proofs.md). For a loop that ends one turn early, `omega` even gave the counterexample: a list of one move.

## Suggestion

A shuffle that requires its indices to be in range. `swizzle_dyn` gives 0 for an index past the end, so the compiler adds a `vpaddusb` before `vpshufb`. Our proof knows that every index is below 16, but there is no way to say so. We added the same instruction to a Rust version, side by side with the one without it: one by one it went from 11.3 to 11.9 ms, and four at a time from 4.0 to 4.9 ms. Rattle has it and takes 11.9 and 3.1 ms. One by one the cost is about as small as the difference between two sessions of measuring. The `unchecked_` forms of the additions already work this way.

`Simd::from_array` could also be a `const fn`, as in Rust. Now a constant vector has to be made in a function.

## What is not proved

- **That the six turns are those of a real cube,** as in [the version without vectors](2026-12-22-proved-shortcut-equals-the-simple-version.md).
- **How fast it is.** That is only measured.
- **What Rattle itself takes on trust,** such as its model of the processor. Its `docs/THREAT_MODEL.md` lists that.

## What we don't know

Whether this holds for other programs. These loops do little but shuffle bytes, which suits vectors very well, and we measured on one processor.

That Rust version computes the index of the table as Rattle's does, `a * 216 + b * 36 + c * 6 + d`, for which rustc uses vectors. With `((a * 6 + b) * 6 + c) * 6 + d` it uses plain registers and takes 3.0 ms, not 4.0. We gave Rust the better one, and didn't try it in Rattle.
