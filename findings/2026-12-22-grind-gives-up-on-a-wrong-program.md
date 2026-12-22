---
title: "On a long text built piece by piece, `grind` proves the right program but gives up on a wrong one, and `rw` with `simp` names the wrong byte"
kind: diagnostics
impact: medium
status: observed
upstream: not found in docs
found: 2026-12-22
---

## What happens

A function writes a JSON report to a `Vec<u8>` in 14 calls, each with `ensures { out.new ≡ out.old ++ … }`. The spec is the same text, joined with `++`. Two answers prove it:

- `grind only (append_assoc, …)`, with the 16 facts that the calls give, in any order.
- `rw` with each fact from the last to the first, and `(simp append_assoc refl)` at the end.

Then we planted bugs. With two of them, `true` and `false` swapped and two fields in the other order, the first answer says:

```
error: `grind` stopped at its own limit of parts compared in values that are to be equal, so the goal may hold; prove a part of the goal as a lemma of its own, with fewer hypotheses in reach
```

That is honest, but it doesn't say whether the program is wrong. We planted a third bug, a missing line feed at the end, against the second answer only:

```
error: computed as far as they go, the two types differ only where one has `10 ∷ []` (expected) and the other has `[]` (found)
```

10 is the line feed. For a wrong value in the middle the message points at it in the same way.

## Why it matters

Who breaks the program later sees the message, not who wrote the proof. "The goal may hold" sends them to repair the proof.

## Limits

- With `(simp append_assoc)` and no `refl`, the message says to "give a proof of that as the last argument" and doesn't point at the difference.
- With two fields in the other order, the `rw` answer doesn't point at the place either: "the first 4096 bytes of the two types are identical".
- `rw` needs the facts in order and by name, so an edit to the program can rename them.

## Workaround

Once `grind` proves such a goal, change it for the chain of `rw`, and read what it says about a planted bug.

## To do

A minimal crate with three pieces of text. We haven't checked from how many pieces `grind` gives up.
