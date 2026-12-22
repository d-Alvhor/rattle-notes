---
title: "Works well: 16 planted bugs were refused, each at the place that the bug breaks"
kind: soundness
impact: high
status: observed
upstream: documented
found: 2026-12-22
---

## What happens

We have two proved crates that judge solutions to a Rubik's cube. We planted 16 bugs, one at a time, and the build refused all of them. That alone proves little, because [a missing name also makes a build fail](2026-12-22-edit-renames-facts-in-proofs.md). So we did it again and checked three things for each bug:

1. **The reason.** We read what Rattle couldn't prove, and where.
2. **A harmless edit in the same place.** If that is refused as well, the refusal says nothing about the bug.
3. **An input that shows the bug.** "Not proved" isn't the same as "false". We ran the healthy code and the edited code, as plain Rust, on the same 10,813 checks.

| Planted bug | What Rattle couldn't prove | An input that shows it |
|---|---|---|
| Wrong sticker in the table for `U2` | `row`, its result | `U2` on 54 different stickers |
| Limit off by one | `decide`, the exit for "too long" | an empty answer with limit 0 |
| Limit not checked | `decide`, its last exit | `U` with limit 0 |
| Double space accepted | `close`, its result | ` U` |
| Wrong position of a fault | `scan`, the exit for a trailing space | `U ` gives 2, not 1 |
| `B` read as `D` | `face_of`, its result | `B` |
| Each move starts from the first state | `play`, the loop's invariant | `U R` |
| Never compares with the solved cube | `is_solved`: `true` expected, `false` found | an empty answer to an unsolved cube |
| Half and reverse turns swapped | `row`, its result | `U2` |
| False fact about the table, in a lemma | `12` expected, `16` found | no code changes |
| False claim about the number of moves | `k + 1` expected, `k` found | no code changes |
| Long lines not refused | `on_line`, two exits | a line of 1,501 bytes |
| Limit of 1,499 bytes and not 1,500 | `on_line`, the exit for long lines | a line of 1,500 bytes |
| Missing line feed accepted | `on_line`, its last exit | `U` with no line feed |
| Each cube gets the first line | `judge_answers`, the loop's invariant | any file that isn't empty |
| Line feed not skipped | `take_first`, the clause about the rest | a file with one empty line |

- None of the 16 was refused over a missing name.
- 15 of the 16 harmless edits build. None of the harmless edits changed a result.
- The 14 bugs in code all change a result.

**The exception is the claim about the number of moves.** There the harmless edit, `k + 0` or `0 + k` in place of `k`, was refused too. The proof is written by hand for the claim as it stands, so any rewording breaks it. The planted claim is false all the same: an empty answer to a solved cube gives `Solved 0`, and no list with one move is written as an empty line.

**Later the same day we made this a permanent check, now with 97 bugs in five crates.** Each one is a small edit with its own harmless twin, and one command builds them all, each in its own copy of the crate. All 97 are refused where we expected, and all 97 twins build. For the claim about the number of moves we now plant `limit + 1` for `limit`, and the twin only renames the bound variable, which the handwritten proof accepts.

The first run found two mistakes of ours. One bug was refused in a handwritten proof and not in the function that we had named. Another read the same sticker twice, so a fact that a proof names was gone: it was refused over a missing name, which proves nothing. We planted a different bug instead.

**The same mistake in the code and in the spec builds, unless an example disagrees.** In the last round we planted 11 changes that were made everywhere at once, such as the letter `B` written `M`, `U` and `D` swapped, every turn reversed, or 100,001 cubes instead of 100,000. Without worked examples, 9 of the 11 built. So we added examples that a person can check by hand, with bytes written as numbers and stickers one by one, and all 11 are refused there.

## How to reproduce

The program isn't public yet. All the edits and errors, shortened, are in [`bench/raw`](../bench/raw/2026-12-22-planted-bugs.txt). The run with 97 bugs is in [another file](../bench/raw/2026-12-22-planted-bugs-97.txt).

## Why it matters

"The build refuses bugs" is the main reason to use Rattle, and it is easy to test badly.

One of our own harmless edits was refused at first. We had written `at - 2 + 1` for `at - 1`, and Rattle asked for a proof of `2 ≤ at`. That does hold there, but nothing in our loop's invariant said so. A refusal means "not proved", which can also happen to correct code.

## What could be better

The wrong sticker and the swapped turns give the same goal, `row`'s result for any of the 18 moves. A counterexample, such as "for `U2`", would tell them apart.

## Limits

We chose the bugs ourselves, and they are all in code that the contracts cover. A bug in the spec is refused only if something else disagrees with it. In 40 of the 97 we planted the bug in a definition, 35 of them with a change in the code too, and a second definition, a lemma or a worked example caught it. A bug in a definition that nothing else checks, or in the thin `main` around these crates, wouldn't be refused.
