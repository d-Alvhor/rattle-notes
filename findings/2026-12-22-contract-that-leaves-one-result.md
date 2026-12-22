---
title: "Works well: we proved that a contract leaves only one possible result"
kind: soundness
impact: medium
status: observed
upstream: partly documented
found: 2026-12-22
---

## What happens

A contract can be true of a wrong program, if it says too little. One way to rule that out is to prove that two results that both satisfy the contract are equal. Then no program that returns anything else can keep it.

We did it for a report with six fields (a list of verdicts, three counts, whether the file is valid, and the first failure). Its contract is a set of separate promises about the lines of a file, and none of them mentions how the program computes them. The statement is one line:

```
pub report-once : (states : List (List ℕ)) (text : List ℕ) (limit : ℕ) (a b : Report) → limit ≤ 500
    → ReportFor states text limit a → ReportFor states text limit b → a ≡ b
```

The proof took 137 lines, imports included, and passed its trial on the second run. The first run only had tuples written in the wrong shape.

## Why it matters

Planted bugs show that a contract refuses those bugs. This shows that it refuses all of them, as long as the definitions in the contract say what you mean. A person still has to read those.

It also shows which promises are needed. While the function still returned an empty report, the build accepted three of its clauses, because they only spoke of entries that weren't there. The clause that asks for one entry for each cube is what closes that hole, and the proof uses it.

## Suggestion

The Rattle skill says that "a contract can be too weak and still prove", and to break the body on purpose. It could add this as the next step, for a function whose result matters enough.

## To do

Make a small example that can be published on its own.
