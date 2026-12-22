---
title: O3 left four independent random number generators scalar, and rustc put them in one vector
kind: performance
impact: medium
status: observed
upstream: partly documented
found: 2026-12-22
---

## What happens

A loop advances four independent xorshift generators, one for each quarter of a sequence, and uses their numbers to compose Rubik's cube turns. rustc puts the four states in one AVX2 register and shifts them together. Rattle does every shift four times.

| 30 million cube turns | Rattle O3 | rustc O3 |
|---|---|---|
| Four `u64` states | 33.2 ms, 336 instructions in the loop | **22.0 ms**, 233 instructions |
| One `Simd<u64, 4>`, written by hand | **23.5 ms** | 25.4 ms |

Medians of 7 on one pinned core. Each row was measured in a separate run, so compare within a row. Raw output: [first row](../bench/raw/2026-12-22-math-vector-attempts.txt) (`rattle-simd2`, `rust-simd2`) and [second row](../bench/raw/2026-12-22-math-four-generators.txt) (`rattle-math`, `rust-math`). With overflow checks on, rustc took 20.7 ms in the first row, so the checks aren't the reason.

The backend's README lists superword vectorization among its passes. It just didn't act on this loop, and we don't know why.

## What we got wrong first

We thought that Rattle was slower because it kept arrays of four states in memory. Writing them as four variables changed nothing (33.5 and 33.2 ms). The disassembly showed the real difference.

## How to reproduce

The second row is [`bench/math.rs`](../bench/math.rs), with [`bench/math.sh`](../bench/math.sh). For the first one, replace `Four64` by four `Rng` values, and call `next` on each one.

## To do

Minimal case: the four generators alone, without the cube.

## Workaround

Use `std::simd`. Rattle has it without a nightly compiler, and it closed the gap here.
