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

## Why it matters

The clause that is easy for a person to read is usually the one that follows from the exact one. Making it expensive pushes authors to leave it out.

## Suggestion

A clause that may assume the ones before it, proved once from them and not at each exit. For example `ensures … by lemma_name`.

## Workaround

Split the function: an inner one with the exact contract, and an outer one that calls it and adds the readable clause from the lemma.

## To do

Reduce it to a small example. This comes from the notes of the cube referee, written by AI agents, and hasn't been isolated yet.
