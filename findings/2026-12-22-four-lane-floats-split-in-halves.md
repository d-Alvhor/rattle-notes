---
title: In a loop over f64x4 values, much of the arithmetic is done in 128-bit halves
kind: performance
impact: medium
status: observed
upstream: not found in docs
found: 2026-12-22
---

## What happens

The `nbody` of [`bench/math.rs`](../bench/math.rs) keeps places and speeds in `Simd<f64, 4>`. The same source gives this for one step of the simulation:

| In the loop | Rattle O3 | rustc O3 |
|---|---|---|
| Instructions | 389 | 177 |
| `vsubpd` (the source has 20) | 40 | 20 |
| Float arithmetic and moves that use only 128-bit registers | 181 | 1 |
| Time | 160 ms | 135 ms |

The times are medians of 7 on one pinned core ([raw output](../bench/raw/2026-12-22-math-four-generators.txt)). Rattle takes about 1.2 times as long as rustc. It is the only one of our eight tests where that gap stays after rewriting it with explicit vectors.

A typical piece of Rattle's code works on the two halves in turn, and moves them to and from the stack:

```
vpshufd xmm1,xmm1,0x44
vmovups ymm15,YMMWORD PTR [rsp+0x410]
vmovups ymm6,YMMWORD PTR [rsp+0x750]
vmulpd xmm2,xmm15,xmm6
vmovups ymm14,YMMWORD PTR [rsp+0x3f0]
vmulpd xmm5,xmm14,xmm6
```

rustc uses `vbroadcastsd` or `vpermpd` and one 256-bit product.

## How to reproduce

Build both with [`bench/math.sh`](../bench/math.sh), and look at the loop with `vsqrtpd` in `objdump -d` of `rattle-math` and `rust-math`.

## What we tried

Replacing the arrays that go in and out of the vectors by `simd_swizzle!` made it worse: 239 ms, with 516 instructions, 53 of them `vpalignr`. rustc's time hardly changed (135 ms). Raw output: [`math-vector-attempts`](../bench/raw/2026-12-22-math-vector-attempts.txt), `rattle-simd2` and `rust-simd2`.

## Changes to the compiler that did not help

The step that joins two 128-bit instructions into a 256-bit one is `x86/double`. We rebuilt the compiler with one change at a time. The first row is the control: with no change, the rebuilt compiler is byte-identical to the installed one. [Raw output](../bench/raw/2026-12-22-compiler-pairing-attempts.txt).

| Change | 256-bit instructions in the loop | 128-bit | `nbody` |
|---|---|---|---|
| None | 138 | 248 | 163 to 170 ms |
| Look 256 rows ahead for a partner, not 24. With 64, the whole program has the same counts | 139 | 244 | 165 ms |
| Make joining free, or worth far more (`ACROSS`, `SAVED`) | 153 | 236 | 173 to 175 ms |
| 16 rounds of search, not 4 | 138 | 248 | 166 ms |
| Start pairs also at two like operations side by side | 138 | 248 | 168 ms |

So it is neither the distance, the number of rounds nor the cost. With joining for free, only a few more pairs form, and the loop gets slower.

## What we don't know

What does keep the rows apart. In both versions, single lanes are taken out of a vector and spread over another one, so that is the first thing to try alone.

## Suggestion

Keep a 256-bit value whole when one of its lanes is read or spread, with `vpermpd`, `vperm2f128` and `vbroadcastsd`.
