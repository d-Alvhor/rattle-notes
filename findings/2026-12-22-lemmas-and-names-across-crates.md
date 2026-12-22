---
title: Sharing lemmas and naming constructors across crates has rules you find by failing
kind: ergonomics
impact: low
status: observed
upstream: partly documented
found: 2026-12-22
---

## What happens

Three rules cost time while splitting a program into two crates:

- `proofs/` can't be imported by another crate. Shared lemmas have to go in `lemmas/`.
- A clause can't name a constructor of another crate, so the spec has to wrap it in a definition.
- A helper under `where` can't call the lemma that it belongs to.

The error messages said what to write in nearly every case, which is worth keeping.

## Suggestion

A short page on how to split a proved program into crates, with these three rules and an example.

## To do

Isolate each rule in a minimal crate and keep its exact message here.
