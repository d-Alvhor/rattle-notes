---
title: A small edit to the program renames the facts that proofs use, and that can look like a caught bug
kind: ergonomics
impact: medium
status: observed
upstream: partly documented
found: 2026-12-22
---

## What happens

A proof reaches the program's facts through names made from the shape of the code. A loop had this branch, and its proof used `way.if-x.is` for `33 <= x`:

```rust
} else if 33 <= x && x <= 126 {
```

We planted a bug, a tab accepted as a visible character:

```rust
} else if x == b'\t' || 33 <= x && x <= 126 {
```

The trial refused it, with this (we cut the first line, which prints the whole record):

```
  --> referee/proofs/Lib.antt:96:83
   |
96 |                 (sym (read-at-print loop.token loop.at x rest way.if-x-eq32.is way.if-x.is way.if-x-le126.is))
   |                                                                                   ^^^^^
      has no field `if-x`
      its fields are `if-x-eq32`, `after-if-x-eq9-else-x-eq32`, `next-token`, `moves-is`, `token-is`
```

So it failed because a name was gone, not because the code was wrong. A correct edit with one more condition should fail in the same way.

The same bug without a new branch, `9 <= x && x <= 126`, fails for the real reason:

```
error: expected type `33 ≤ known.in-Some.field-0.now`, but this has type `9 ≤ known.in-Some.field-0.now`
```

**A second case, where only a number changed.** The name of a fact also holds the constant that it compares with. In another crate we changed `if rest.len() > 0` to `if rest.len() > 55`, a bug, and got this:

```
error: record `Rattle.batch.crate.needs.read_states-known-12` has no field `if-len-gt0` (did you mean `if-len-gt55`?)
```

The branch and the shape of the code were the same. Planted in another way, by returning `Some(states)` in that branch, the bug fails for the real reason: `returns-then-len-gt0`, the goal of that exit.

## Why it matters

- **Upkeep.** An edit that keeps the meaning can break proofs. Rattle's skill for AI agents says it ("Names come from the code's shape", "Edits rename goals, so prove once the design holds still"). We didn't find it in the guide or the reference.
- **Testing the proofs.** "I broke the code and the build refused it" is weaker evidence than it seems if the refusal is only a missing name.

The list of the fields that do exist is very helpful, and worth keeping.

## Suggestion

A way to name a branch or a condition in the source, as a loop's label already does for a loop, so that its facts keep their name when the code around it changes. And a mention in the guide.

## Workaround

- Do the reasoning in lemmas about the spec, which don't depend on the code's shape, and keep the answers in `proofs/` short.
- When planting a bug, keep the shape of the code, and read the error: a missing field doesn't count.

## To do

Minimal case: a function with one `if`, a handwritten answer that uses its fact, and then an edit that keeps the meaning, such as `x == 40 || 33 <= x && x <= 126`.
