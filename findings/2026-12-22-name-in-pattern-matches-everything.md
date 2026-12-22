---
title: In a contract's pattern, a constant or a misspelled name can match everything, but a missing import is refused
kind: soundness
impact: high
status: observed
upstream: documented
found: 2026-12-22
---

## What happens

According to Rattle's documentation, a name in a pattern that isn't a constructor in scope binds a new variable. A forgotten import, a typo or a constant is enough, so `Some LIMIT` matches any `Some`. The contract then says less than it seems to, and still passes. The [threat model](https://github.com/anthropics/rattle/blob/main/rattle/docs/THREAT_MODEL.md) lists it under "Misleading contracts", and its details page adds that a misspelled constructor after the first case does it too, in a clause or in `specs/`, "and AnTT's warning isn't shown".

We found it in the documentation, and it changed how we write and check specs. Then we tried the commonest case, a constructor that isn't imported, and **the build refuses it**.

## What we tried

At commit `3237c149`, one crate for each row. The crate has `pub enum Verdict { Good, Bad, Worse }`, and `specs/Lib.antt` has one clause for each variant:

```
abbrev pub Holds : Verdict → ℕ → Type 0
Holds Good n = n ≡ 0
Holds Bad n = n ≡ 1
Holds Worse n = n ≡ 2
```

| Left out of the import | `bazel build` |
|---|---|
| The first one, `Good` | Refused |
| The middle one, `Bad` | Refused |
| The last one, `Worse` | Refused, with another message |

For `Bad`:

```
error: `Bad` names no constructor here, so it is a variable and matches every value; for the constructor write `Rattle.p3_falta_bad.types.Bad` — clauses 2, 3 all match `Holds Bad n`
 --> p3_falta_bad/specs/Lib.antt:8:1
  |
8 | Holds Worse n = n ≡ 2
  | ^^^^^^^^^^^^^^^^^^^^^
      the first takes it, so the others can never apply
```

For `Worse`, where no later clause is left over:

```
error: for the constructor write `Rattle.p3_falta_worse.types.Worse`; for a variable take another name, or `_` (at an implicit place, after its name: `{x = …}`)
 --> p3_falta_worse/specs/Lib.antt:8:7
  |
8 | Holds Worse n = n ≡ 2
  |       ^^^^^
      `Worse` names no constructor here, so it would be a variable and catch every case that is left; but the type of a case that it catches has a constructor of that name
```

Both say what is wrong and what to write. With everything imported and a function that breaks the spec, the build failed at the goal, as it should. The disk of our machine filled up during the run, so the control that should pass never finished. That is why this note says "observed".

## Why it matters

Definitions by cases are the natural way to write a readable spec. Ours has one clause for each verdict of a referee:

```
ReasonHolds TooLong _ text limit = …
ReasonHolds NotSolved state text limit = …
ReasonHolds Missing _ text _ = text ≡ []
```

If a clause took cases that aren't its own, the proof might still pass, and a person who reads the spec would see nothing wrong. It is a mistake in the one part that nobody but the reader checks.

## What we don't know

- The cases that the documentation lists and we haven't tried: a misspelled constructor that stands for several variants, a constant such as `Some LIMIT`, and any of them in a contract's clause instead of `specs/`.

## Suggestion

- If the cases above are still silent, refuse them as the missing import is refused: a capitalized name in a pattern that isn't a constructor in scope is almost surely a mistake.

## Workaround

- In a clause, write `result ≡ types.X` and not a pattern.
- For definitions by cases, prove that a case is false of an input for which an earlier clause wouldn't be. This one passed for us, and shouldn't if an earlier clause had also taken `Missing`:

```
check-3 : (s : List ℕ) (x : ℕ) → ReasonHolds Missing s [ x ] 20 → ⊥
check-3 _ _ is = absurd (cc only is)
```

  Choose the input with care. Our first checks used an empty file for every verdict. For that input several clauses are false alike, so those checks would pass even if one clause had taken another's place.

## To do

Run the control and the untried cases, and keep what the trial and the build print.
