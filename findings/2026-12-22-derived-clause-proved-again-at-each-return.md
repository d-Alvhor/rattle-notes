---
title: A clause that follows from another one is proved again at every return
kind: ergonomics
impact: medium
status: observed
upstream: not found in docs
found: 2026-12-22
---

## What happens

A parser had two `ensures` clauses. One gave its exact value (`result ≡ specs.parse line.now`). The other, an "if and only if" about accepted lines, follows from the first by a lemma. The default tactic had to prove the second one afresh at each `return` of the state machine, where the lemma isn't obvious.

Goals are named after the exit that they belong to. In the same program, a boolean function with a `return` inside a loop has `is_solved-returns-then-state` and `is_solved-returns`, and an error in another function named only the exit that failed:

```
error: `skim` has goals that its tactic doesn't prove
    goal returns-in-Unknown, line 44 : ⟦result ≡ specs.first_fault line.now⟧ where …
```

With the workaround below there is a single goal. This is a third clause, added later to the outer function, before we wrote its proof:

```
error: `parse` has goals that its tactic doesn't prove
    goal returns-clause-refuses, line 142 : ⟦(fault : types.Fault) → (result ≡ Err fault) ↔ specs.FirstFault true line.now fault⟧ where line = args.line, result = scan.result
```

Its answer in `proofs/` took three lines, from a lemma about the spec. We don't have the output of the version without the split.

## Why it matters

The clause that is easy for a person to read is usually the one that follows from the exact one. Making it expensive pushes authors to leave it out.

## Suggestion

A clause that may assume the ones before it, proved once from them and not at each exit. For example `ensures … by lemma_name`.

## Workaround

Split the function: an inner one with the exact contract, and an outer one that calls it and adds the readable clause from the lemma.

## To do

Reduce it to a small example. This comes from the notes of the cube referee, written by AI agents, and hasn't been isolated yet.
