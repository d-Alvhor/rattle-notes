---
title: In a contract's pattern, a name that isn't a constructor can match everything, but the build refuses the usual cases
kind: soundness
impact: high
status: reproduced
upstream: documented
found: 2026-12-22
---

## What happens

According to Rattle's documentation, a name in a pattern that isn't a constructor in scope binds a new variable. A forgotten import, a typo or a constant is enough, so `Some LIMIT` matches any `Some`. The contract then says less than it seems to, and still passes. The [threat model](https://github.com/anthropics/rattle/blob/main/rattle/docs/THREAT_MODEL.md) lists it under "Misleading contracts", and its details page adds that a misspelled constructor after the first case does it too, in a clause or in `specs/`, "and AnTT's warning isn't shown".

We found it in the documentation, and it changed how we write and check specs. Then we tried the commonest cases in `specs/`, a constructor that isn't imported and a misspelled one, and **the build refuses both**. So at this commit the documentation is more pessimistic than the tool about them.

## What we tried

At commit `3237c149`, one crate for each row. The crate has `pub enum Verdict { Good, Bad, Worse }`, and `specs/Lib.antt` has one clause for each variant:

```
abbrev pub Holds : Verdict → ℕ → Type 0
Holds Good n = n ≡ 0
Holds Bad n = n ≡ 1
Holds Worse n = n ≡ 2
```

| Crate | `bazel build` |
|---|---|
| Everything imported, right code | Passes |
| Everything imported, code that breaks the spec | Refused at the goal, as it should |
| Not imported: the first one, `Good` | Refused |
| Not imported: the middle one, `Bad` | Refused |
| Not imported: the last one, `Worse` | Refused, with another message |
| Misspelled: `Holds Bda n` as the last clause, for `Bad` and `Worse` | Refused |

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

For the misspelled one, which the trial (`.dev`) refuses too:

```
error: this pattern binds a variable spelled like a constructor: `Bda` is near `Bad`, but matches every `Verdict` here. To match `Bad`, write `Rattle.p3_errata.types.Bad`; for a variable that is not used, write `_`
 --> p3_errata/specs/Lib.antt:7:7
  |
7 | Holds Bda n = n ≡ 1
  |       ^^^
```

All of them say what is wrong and what to write.

## Why it matters

Definitions by cases are the natural way to write a readable spec. Ours has one clause for each verdict of a referee:

```
ReasonHolds TooLong _ text limit = …
ReasonHolds NotSolved state text limit = …
ReasonHolds Missing _ text _ = text ≡ []
```

If a clause took cases that aren't its own, the proof might still pass, and a person who reads the spec would see nothing wrong. It is a mistake in the one part that nobody but the reader checks.

## What we don't know

- The cases that the documentation lists and we haven't tried: a name that isn't near any constructor's, a constant such as `Some LIMIT`, a literal with a suffix, and any of these mistakes in a contract's clause instead of `specs/`.

## Suggestion

- Update the threat model: it says that AnTT's warning about a misspelled constructor "isn't shown", and here it is an error.
- If the untried cases are still silent, refuse them in the same way.

## Workaround

- In a clause, write `result ≡ types.X` and not a pattern.
- For definitions by cases, prove that a case is false of an input for which an earlier clause wouldn't be. This one passed for us, and shouldn't if an earlier clause had also taken `Missing`:

```
check-3 : (s : List ℕ) (x : ℕ) → ReasonHolds Missing s [ x ] 20 → ⊥
check-3 _ _ is = absurd (cc only is)
```

  Choose the input with care. Our first checks used an empty file for every verdict. For that input several clauses are false alike, so those checks would pass even if one clause had taken another's place.

## To do

Try the remaining cases, and keep what the trial and the build print.
