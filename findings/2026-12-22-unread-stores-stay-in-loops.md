---
title: An array longer than 8 bytes that a loop fills by index is written to the stack, though nothing reads it there
kind: performance
impact: medium
status: reproduced
upstream: not found in docs
found: 2026-12-22
---

## What happens

This is the core of our Rubik's cube programs:

```rust
let mut next = [0; N];
let mut i = 0;
while i < N {
    next[i] = state[places[i] as usize];
    i += 1;
}
```

O3 unrolls the loop, builds `next` in registers with shifts and `or`, and uses that. It also writes `next` to the stack byte by byte, first zeros and then each value, and no instruction reads those bytes:

```
movzx  r12d,BYTE PTR [rbp+rcx*1+0x0]
mov    BYTE PTR [rbp+0x121],r12b
...
shl    r12,0x8
or     rdi,r12
```

We counted such stores in one function for each length, inside its loop ([raw output](../bench/raw/2026-12-22-unread-stores.txt)):

| Length of the array | 4, 6, 8 | 10 | 12 | 14 | 16 | 20 | 24 | 28 | 32 |
|---|---|---|---|---|---|---|---|---|---|
| Unread stores, Rattle O3 | 0 | 2 | 4 | 7 | 16 | 22 | 26 | 31 | 24 |
| Unread stores, rustc O3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

## Why it matters

In our proved cube, 26 of the 293 instructions of the loop are such stores. rustc's code for the same source is faster, although it checks its indices and Rattle's proved code doesn't. 10 million turns, medians of 9 runs in ms ([raw output](../bench/raw/2026-12-22-table-of-words-duel.txt)):

| | One by one | Four at a time |
|---|---|---|
| Rattle O3, proved: no checks | 184.6 | 46.5 |
| Rattle O3, unproved: with checks | 166.5 | 49.1 |
| rustc O3, safe | 124.6 | 41.5 |
| rustc O3, safe, with overflow checks as in Rattle | 169.2 | 51.7 |
| rustc O3, `unsafe` reads with no checks | 114.8 | 35.1 |

The last row shows what a proof is worth here: without checks, rustc's code is 8 to 15% faster than its safe code. Rattle's proved code has no checks either, and nobody had to write `unsafe`, but the rest of the code is slower.

We don't know how much of the gap these stores cause. A compiler changed as below drops half of them from the version with `unsafe` reads, which becomes 5% faster: from 159.4 to 151.5 ms, and from 45.4 to 43.3 ms. rustc takes 109.7 and 33.8 ms for the same source ([raw output](../bench/raw/2026-12-22-unread-stores-cause.txt)). The rest of the loop differs too. rustc's has 172 instructions per turn, 29 of them on vectors. Rattle's has 327, none on vectors, and 312 after the change. We haven't separated what each difference costs.

[With `Simd`](2026-12-22-safe-vectors-match-intrinsics.md) the proved program takes 12 ms.

## Why the stores stay

`simplify/src/cleanup/forgotten.rt` drops a store if nothing can read it before it is written again, or before a marker that says that the variable's life has ended. Two things stop it in the functions of the table above. We found them by changing the compiler and counting again ([raw output](../bench/raw/2026-12-22-unread-stores-cause.txt)):

| Length of the array | 10 | 12 | 14 | 16 | 20 | 24 | 28 | 32 |
|---|---|---|---|---|---|---|---|---|
| Unread stores, compiler as it comes | 2 | 4 | 7 | 16 | 22 | 26 | 31 | 24 |
| 1: a load with an index reads nothing else | 0 | 0 | 0 | 0 | 22 | 26 | 31 | 24 |
| 2: no marker is needed | 2 | 4 | 7 | 16 | 22 | 25 | 31 | 23 |
| Both | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

1. **A load with an index counts as reading the whole stack area.** `state[places[i]]` can only read `state`, but by then it is a load at some place in the area, and `before` answers `None => 0`: every store above it has to stay. So each load of `state` keeps the stores to `next`.
2. **An array that is returned through memory gets no marker.** That starts above 16 bytes. As we read it, `taken` in `lowering/src/statement/ended.rt` leaves out storage for which `is_rooted` holds.

**In the cube there is at least one more cause, which we haven't found.** Both changes together drop half of its stores with `unsafe` reads (from 26 to 13, and from 52 to 26), and none in the version that checks its indices.

These changes only show the causes. The first one would be wrong in general, since an index can reach another variable's bytes as far as this pass knows.

## Suggestion

Let a load or store with an index say which variable it stays in. The lowering knows it, and the borrow checker or the proof guarantees it. LLVM has this from `alloca`, where an address made from one variable can't reach another. A known range of the index wouldn't be enough: in our proved cube the index is a `u8` from memory, so all that the pass could see is that it is below 256.

## Workaround

Build the array at once, `[state[places[0] as usize], state[places[1] as usize], ...]`, as in [`race_at_once.rs`](../verified/race/race_at_once.rs). A macro can write it. Medians of 9 runs in ms ([raw output](../bench/raw/2026-12-22-arrays-at-once.txt)):

| | One by one | Four at a time |
|---|---|---|
| Rattle O3, unproved, filled in a loop | 167.7 | 48.7 |
| Rattle O3, unproved, built at once | 155.5 | 39.9 |
| rustc O3, safe, filled in a loop | 125.5 | 40.5 |
| rustc O3, safe, built at once | 134.2 | 38.8 |

Four at a time, that makes Rattle's code 18% faster and level with rustc's. It depends on inlining, though: with `#[inline(never)]` on both functions, four at a time goes only from 45.6 to 44.1 ms, and rustc takes 39.1 ([raw output](../bench/raw/2026-12-22-unread-stores-cause.txt)). We haven't proved this version.
