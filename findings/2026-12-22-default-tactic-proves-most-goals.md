---
title: "Works well: with the loop invariants given, the default tactic proved 8 of 12 functions alone"
kind: ergonomics
impact: medium
status: observed
upstream: partly documented
found: 2026-12-22
---

## What happens

We wrote a crate that decides whether a 54-sticker state is a possible Rubik's cube: centers, real pieces, no repeats, equal parities, twists and flips that cancel out. It has 12 functions, all `#[total]`, and each has one clause of the form `result ≡ specs.f ..`.

We gave the invariants of its ten loops. The default tactic then proved every goal of eight functions, including:

- The function that calls all the others and joins their answers with `&&`.
- The parity of a permutation, by a loop that keeps a running sum modulo 2 while the spec counts inversions.
- That each index read from a constant table is in bounds, from an invariant that says so of the rest of the table.

The other four functions needed one answer each. Two say that the program's table of colors is the one that the spec computes. Two put one step of a loop that fills two vectors together with a recursive definition.

The tactic was `auto` with five small lemmas:

```antt
pub ruleset default_tactic = (auto, append-nil, centers-list, front-rest, get-at, nothing-left)
```

`append-nil` is the library's. The other four are ours, and between them take about 20 lines. For example, `front-rest` says that a list with a first element `x` is `x ∷ drop 1 l`.

**A second crate, a parser of a file with a header and lines of 54 bytes.** It also has 12 functions, all `#[total]`. With the invariants given, `auto` alone proved six. The library's `with_elements`, which its comments offer "for code whose spec reads a list by `get_or`", proved two more: the ones that read fixed positions such as `text[54]`. So eight of 12 again, this time with no lemmas of ours in the tactic. The other four needed answers written by hand: three with lemmas of ours, and one with the library's, for a loop that fills an array.

## Why it matters

The person decides what each loop keeps true, and little else. The contracts, the program and the invariants are what took thought.

## What helped

- Specs that recurse on a list, and loops that go over the same list, with an invariant on `now.x-iterator`.
- `while rest.len() > 0` with `rest = rest.split_at(1).1`, instead of an index, where the loop also needs the elements that come after.
- Running sums kept reduced, as in `(sum + x % 3) % 3`, so that nothing can overflow.

## Limits

Two small crates about lists and small numbers. In the first, we didn't try it without our four lemmas once the invariants were in place, so we can't say which of them were needed.
