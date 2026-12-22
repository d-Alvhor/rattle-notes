---
title: In a contract's pattern, a name that isn't a constructor in scope matches everything
kind: soundness
impact: high
status: open question
upstream: documented
found: 2026-12-22
---

## What happens

According to Rattle's documentation, a name in a pattern that isn't a constructor in scope binds a new variable. A forgotten import, a typo or a constant is enough, so `Some LIMIT` matches any `Some`. The contract then says less than it seems to, and still passes. The [threat model](https://github.com/anthropics/rattle/blob/main/rattle/docs/THREAT_MODEL.md) lists it under "Misleading contracts", and its details page adds that a misspelled constructor after the first case does it too, in a clause or in `specs/`, "and AnTT's warning isn't shown".

**We haven't been bitten by it, and haven't tried to reproduce it.** We found it in the documentation, and it changed how we write and check specs.

## Why it matters

Definitions by cases are the natural way to write a readable spec. Ours has one clause for each verdict of a referee:

```
ReasonHolds TooLong _ text limit = …
ReasonHolds NotSolved state text limit = …
ReasonHolds Missing _ text _ = text ≡ []
```

If `TooLong` weren't imported, the documentation implies that its clause could apply to other verdicts as well. The proof might still pass, and a person who reads the spec sees nothing wrong. It is a mistake in the one part that nobody but the reader checks.

## What we don't know

- Whether a build at this commit really prints nothing in the case above.
- How often another check catches it by accident, such as a clause that becomes unreachable.

## Suggestion

- Show AnTT's warning in Rattle's trial and build. It exists: "this pattern binds a variable spelled like a constructor".
- Better, refuse it in clauses and `specs/`: a capitalized name in a pattern that isn't a constructor in scope is almost surely a mistake.

## Workaround

- In a clause, write `result ≡ types.X` and not a pattern.
- For definitions by cases, prove that a case is false of an input for which an earlier clause wouldn't be. This one passed for us, and shouldn't if an earlier clause had also taken `Missing`:

```
check-3 : (s : List ℕ) (x : ℕ) → ReasonHolds Missing s [ x ] 20 → ⊥
check-3 _ _ is = absurd (cc only is)
```

  Choose the input with care. Our first checks used an empty file for every verdict. For that input several clauses are false alike, so those checks would pass even if one clause had taken another's place.

## To do

Minimal case: an enum with three variants, a spec with one clause for each, and one variant left out of the imports. Run the trial and the build, and keep what they print.
