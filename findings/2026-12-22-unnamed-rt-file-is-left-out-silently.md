---
title: A `.rt` file that no `mod` names is left out without a word, while an `.antt` file is refused
kind: diagnostics
impact: medium
status: reproduced
upstream: not found in docs
found: 2026-12-22
---

## What happens

At commit `3237c149`, a library whose `src/lib.rt` is proved and names no other module. Beside it, `src/suelto.rt` has one line that isn't even Rattle:

```
esto no es Rattle
```

`bazel build` passes, with proofs on, and prints nothing about that file.

The same mistake with a proof file is an error, in `specs/`, `proofs/` and `lemmas/` alike:

```
error: module `Rattle.p2_proofs.crate.proofs.Suelto` could not be loaded: no `mod` line names this file, so it is no module: add `mod Suelto` (or `pub mod Suelto`) to the header of module `Rattle.p2_proofs.crate.proofs`
 --> p2_proofs/proofs/Suelto.antt:1:1
```

## Why it matters

Rust does the same, so it isn't a surprise by itself. But in a proved crate, a reader takes every contract under `src/` as checked. A file that lost its `mod` line, for example in a merge, still shows its contracts, and nobody has proved them.

It isn't unsound: no code can use a file that isn't compiled.

## Suggestion

The build already gets every file of `src/`. Say so when one isn't part of the crate, with the good message that `.antt` files have.

## Workaround

A check of our own before the build: each `.rt` file needs a `mod` line in its parent, outside comments, strings and braces.
