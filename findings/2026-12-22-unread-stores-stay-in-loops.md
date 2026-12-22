---
title: An array longer than 8 bytes that a loop fills by index is written to the stack, though nothing reads it there
kind: performance
impact: medium
status: observed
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

We haven't measured how much of the gap these stores cause.

## Workaround

Build the array at once, `[state[places[0] as usize], state[places[1] as usize], ...]`, as in [`race_at_once.rs`](../verified/race/race_at_once.rs). A macro can write it. Medians of 9 runs in ms ([raw output](../bench/raw/2026-12-22-arrays-at-once.txt)):

| | One by one | Four at a time |
|---|---|---|
| Rattle O3, unproved, filled in a loop | 167.7 | 48.7 |
| Rattle O3, unproved, built at once | 155.5 | 39.9 |
| rustc O3, safe, filled in a loop | 125.5 | 40.5 |
| rustc O3, safe, built at once | 134.2 | 38.8 |

Four at a time, that makes Rattle's code 18% faster and level with rustc's. We haven't proved this version.

## What we don't know

Why the stores stay. The pass that drops stores before the end of a variable's life is `simplify/src/cleanup/forgotten.rt`. Letting it run later, or keeping its markers for longer, changed nothing.
