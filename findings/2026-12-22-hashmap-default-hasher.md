---
title: HashMap's default hasher has a fixed seed, and only the library's README says so
kind: docs
impact: medium
status: reproduced
upstream: partly documented
found: 2026-12-22
---

## What happens

In Rust, `HashMap::new()` uses random keys, which protects a server from an attacker who picks colliding keys. In Rattle it uses `FoldState`, which is faster and has a fixed seed. `std`'s README says to "use `RandomState` for keys that an adversary picks". The guide and the reference don't mention it.

## Why it matters

**Security.** Rust code that is moved to the Rust dialect compiles unchanged and silently loses that protection.

**Benchmarks.** The same source looks 2.4 times as fast as Rust. Most of that is the hasher:

| 10 million insertions, 1 million keys | Rattle O3 | rustc O3 |
|---|---|---|
| `HashMap::new()` in both | 122 ms | 290 ms |
| `RandomState` in both | 264 ms | 274 ms |

Medians of 5 runs in the first row and of 7 in the second. The rows were measured at different times, so compare within a row. Published comparisons that use the default should say so.

## How to reproduce

`map()` in [`bench/bench.rs`](../bench/bench.rs), with and without `HashMap::with_hasher(RandomState::new())`.

## Suggestion

Say it in the guide's section on the Rust dialect, next to the other differences from Rust. In that dialect, consider making `RandomState` the default, as Rust does, and leaving `FoldState` as the choice for speed.

## Workaround

`HashMap::with_hasher(RandomState::new())` for any key that comes from outside.
