---
title: "Works well: a trial takes seconds, so a proof can grow in small steps"
kind: performance
impact: medium
status: observed
upstream: documented
found: 2026-12-22
---

## What happens

`bazel run //PACKAGE:NAME.dev` rechecks only what changed. On a crate with a parser and its proofs, with the library already checked, Bazel printed this for the first trial of the session:

```
INFO: Analyzed target //referee:referee.dev (174 packages loaded, 8309 targets configured).
INFO: Elapsed time: 9.255s, Critical Path: 0.95s
INFO: Build completed successfully, 6 total actions
```

The whole command took 13 s, with starting Bazel and copying the files included. The full build of two crates with their proofs, after adding some 570 lines of lemmas and with the library cached:

```
INFO: Elapsed time: 10.524s, Critical Path: 8.58s
INFO: 15 processes: 63 action cache hit, 1 internal, 14 linux-sandbox.
INFO: Build completed successfully, 15 total actions
```

These are single runs, on a machine that was also doing other work.

## What we did with it

We added a contract with an "if and only if" between a parser's error and a definition that doesn't mention the parser. The lemmas went in as a few batches, with a trial after each. Every error was about names, imports or the shape of a tuple. No tactic failed on a goal that was true.

An earlier part of the same program had a similar experience: the default tactic proved most goals by itself, among them every exit of the parser's state machine.

## Why it matters

People expect formal proofs to be the slow part. Here the time went into deciding what to state.

Two things helped, and neither is special to Rattle:

- Testing the definitions by brute force in Python first, so as not to try to prove something false.
- Proving facts about the spec in lemmas, and using them for the program in a few lines.

A trial that passes also says what it isn't: "Only a build checks the rest, and gives a verdict." That is the right thing to print.

## Limits

These crates are small, and the proofs are about lists and numbers. We haven't tried proofs about concurrency, IO or pointers.
