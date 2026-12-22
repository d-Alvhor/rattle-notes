---
title: An error inside a proof gives the file and line, but not the name of the lemma
kind: diagnostics
impact: medium
status: observed
upstream: not found in docs
found: 2026-12-22
---

## What happens

Rattle has two kinds of error for a proof that fails, and only one says what failed.

When the default tactic can't prove a contract, the message names the function and the goal:

```
error: `close` has goals that its tactic doesn't prove
   --> referee/src/lib.rt:123:1
    goal returns, line 131 : ⟦result ≡ specs.close token at⟧ where token = args.token, at = args.at, result = match-token.value
```

When a proof written by hand fails, it gives the place and that line of the source:

```
error: expected type `33 ≤ known.in-Some.field-0.now`, but this has type `9 ≤ known.in-Some.field-0.now` — `omega` may prove what is wanted; `omega h` also reads a term `h`
  --> referee/proofs/Lib.antt:96:80
   |
96 |                 (sym (read-at-print loop.token loop.at x rest way.if-x-eq32.is way.if-x.is way.if-x-le126.is))
   |                                                                                ^^^^^^^^^^^
```

The type mismatch is explained very well. But line 96 is 25 lines into the answer to the goal `scan-loop-x-preserved`, and neither that name nor the function's (`scan`) appears.

Some headlines give advice before they say what is wrong. These two errors, in two different lemmas, have the same headline:

```
error: check the values shown by hand: change the goal if they break it, or list a lemma that rules them out; list the hypothesis that the call needs, or take `only` out
   --> referee/lemmas/Faults.antt:170:20
error: check the values shown by hand: change the goal if they break it, or list a lemma that rules them out; list the hypothesis that the call needs, or take `only` out
   --> referee/lemmas/Faults.antt:403:34
```

We only kept the headlines of these two. The text below a headline can be much better. This is a whole message from the same tactic, for a definition that we had weakened on purpose:

```
error: list a lemma about the terms that it did not look into; list the hypothesis that the call needs, or take `only` out — under `only` the hypotheses are just those that the goal binds
   --> answers/lemmas/Reasons.antt:243:50
    |
243 |     let long : ltb limit (length moves) ≡ true = grind only many in
    |                                                  ^^^^^^^^^^^^^^^
      `grind` found no proof. It did not look into `length moves`, so these may not break the goal: the goal fails, where it asks for `ltb limit (length moves) ≡ true`, at `ltb limit (length moves)` = `false`, `compare (suc limit) (length moves)` = `gt`, `limit` = `0`, `length moves` = `0`
```

The counterexample at the end, a limit of 0 and no moves, is exactly what was wrong. It is the last thing in the message, and the headline suggests a missing lemma instead.

## Why it matters

We plant bugs on purpose and want an automatic check that each one is refused *for the right reason*. The natural test is "the error names this lemma". It works for the first kind of error and not for the second, where only a line number is left, and that moves with every edit. CI logs and AI agents have the same problem.

## Suggestion

- Add "in `scan-loop-x-preserved`" to the location line, and for an answer to a goal, the function that the goal belongs to.
- Start each headline with the tactic that failed and the goal, then the counterexample if there is one, and put the advice after it.

## Workaround

Match the file and a piece of the source line, or map the line back to the last declaration above it.

## To do

These outputs are from a trial (`NAME.dev`) of a program that isn't public yet. The minimal case is one crate with a function whose `ensures` is answered in `proofs/` by a wrong term. Check a full build too.
