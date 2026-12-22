---
title: Sharing lemmas and naming constructors across crates has rules you find by failing
kind: ergonomics
impact: low
status: observed
upstream: partly documented
found: 2026-12-22
---

## What happens

Three rules cost time while splitting a program into two crates:

- `proofs/` can't be imported by another crate. Shared lemmas have to go in `lemmas/`.
- A clause can't name a constructor of another crate, so the spec has to wrap it in a definition.
- A helper under `where` can't call the lemma that it belongs to.

The error messages said what to write in nearly every case, which is worth keeping.

The message for the third rule, which came up again in a later proof:

```
error: `stop-read` is not in scope inside its own `where` block: a `where`-bound function is lifted out of the clause as a definition of its own over the clause's variables, so it cannot use `stop-read`. Make the call of `stop-read` in the clause's own right-hand side and pass it to the `where`-bound function as an argument. Pass a function (`λ k. …` round the call) if the `where`-bound function varies an argument of the call, or needs the call in some of its clauses only
```

It gives the reason and the fix, and the fix worked at the first try. We didn't keep the messages for the other two rules.

## Suggestion

A short page on how to split a proved program into crates, with these three rules and an example.

## To do

Isolate each rule in a minimal crate and keep its exact message here.
