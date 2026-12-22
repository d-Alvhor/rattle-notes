---
title: O3 does not carry a constant argument into a recursive function
kind: performance
impact: medium
status: reproduced
upstream: not found in docs
found: 2026-12-22
---

## What happens

`queens(all, cols, left, right)` passes `all` unchanged through every recursive call. When the first call passes a literal, rustc turns `all` into the constant `0x3fff` inside the function and frees a register. Rattle keeps it as an argument.

This one difference decides who wins:

| Board size | Rattle O3 | rustc O3 |
|---|---|---|
| Literal in the source | 127.0 ms | **114.1 ms** |
| Known only at run time | **129.0 ms** | 147.3 ms |

Fastest of 45 runs, one pinned core. Overflow checks were on in both. Raw output: [`queens-constant`](../bench/raw/2026-12-22-queens-constant.txt).

So Rattle's code for the general case is the better one here, by about 14%. It only loses when LLVM can specialize.

## How to reproduce

Compile this with both, and then again with `(1 << size) - 1` where `size` comes from the program's arguments:

```rust
fn queens(all: u32, cols: u32, left: u32, right: u32) -> u64 {
    if cols == all { return 1; }
    let mut free = all & !(cols | left | right);
    let mut n = 0;
    while free != 0 {
        let bit = free & free.wrapping_neg();
        free ^= bit;
        n += queens(all, cols | bit, ((left | bit) << 1) & all, (right | bit) >> 1);
    }
    n
}
```

In the disassembly, rustc compares with `$0x3fff`. Rattle compares `%esi` with `%edi` and moves `all` back into `%rdi` before each call.

## Also visible in Rattle's code

These are observations. Their cost has not been measured.

- `cols`, `left` and `right` are reloaded from the stack on every turn of the loop, while the function saves only `rbx`, `rbp` and `r12`.
- The address that only the overflow panic needs is computed and stored on the stack before the loop, on the path that never panics.

## Suggestion

Specialize a recursive function on an argument that every recursive call passes unchanged and that every outside call passes as the same constant. For the second observation, compute values that only a panic uses inside the panic's block.

## Workaround

Write the value as a `const`, or as a const generic parameter. Not measured yet.
