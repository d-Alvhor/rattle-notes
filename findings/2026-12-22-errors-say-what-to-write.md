---
title: "Works well: most errors say exactly what to write instead"
kind: diagnostics
impact: medium
status: observed
upstream: partly documented
found: 2026-12-22
---

## What happens

While proving a contract of a parser (about 570 lines of lemmas), an AI agent that had never used this part of AnTT made the usual beginner's mistakes. These are the messages, from that session.

A name that doesn't exist, with the right one:

```
error: `⊤` is not in scope; the type with one element is `Unit {0}`, and its element `tt`
```

A habit from another language, with the form that AnTT has:

```
error: `the` is not in scope; there is no type ascription: write `let x : A = e in t`
```

A missing import, with the line to paste:

```
error: `true` is not in scope: add `from RattleGenerated.Prelude use true`, or add `true` to a list of names from `RattleGenerated.Prelude` that is there
```

A tuple that doesn't fit, with both sizes and the type:

```
error: this tuple has 8 components but its type has 4 (if a component of the type is itself a product, it is written as a tuple inside the tuple: `(a , (b , c))`)
```

A variable whose name is taken. The name `no` for a proof that something is false is a constructor of the library:

```
error: write a tuple or a record's pattern, a variable or `_` here; `no` is a constructor, so a variable wants another name
```

A definition that has to be unfolded by name. AnTT tries its own advice before giving it:

```
error: write the line `unfolding native.List.replicate` under the signature, as its one such line: a trial run with it got past this refusal
```

A proof file that no `mod` line names. Nothing would compile it, so a false lemma in it could look proved. The build refuses the crate instead, for files in `specs/`, `proofs/` and `lemmas/` alike:

```
error: module `Rattle.p2_proofs.crate.proofs.Suelto` could not be loaded: no `mod` line names this file, so it is no module: add `mod Suelto` (or `pub mod Suelto`) to the header of module `Rattle.p2_proofs.crate.proofs`
```

A file that a `mod` names is checked even if nobody imports it: an error in such a file failed the build in all three folders.

And for a contract with no proof, the whole goal, everything known at that point, and a skeleton to fill in:

```
    otherwise answer each goal in proofs/, like this:
      from RattleGenerated.Prelude use ThisTarget
      mod proofs ⦃this_target : ThisTarget⦄ where
      from Rattle.referee.crate.needs use parse-returns-clause-refuses-goal
      pub parse-returns-clause-refuses {𝓁} : parse-returns-clause-refuses-goal {𝓁}
```

The same happens in a program that calls a function with a `requires`, and that has no `proofs/` folder yet. The program had already checked `if limit > 500 { return … }` before the call. The error lists that fact and the goal, and then gives the one line that was missing:

```
error: `report` has goals that proofs/ doesn't answer
    ...
      if-limit-gt500 : { is : args.limit ≤ 500; }
    goal judge_files-report-requires, line 102 : ⟦limit ≤ 500⟧ where limit = args.limit
    ...
    to have the default tactic try every goal, put this line in proofs/Lib.antt:
      pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
```

With that line and nothing else, a program of 230 lines that calls four proved functions passed.

## Why it matters

Each of these took one more run to fix, without opening the documentation. AnTT is new and few examples of it exist, so the error message is where a person or an AI agent learns the language.

## What could be better

- An error inside a proof [doesn't name the lemma](2026-12-22-proof-errors-do-not-name-the-lemma.md).
- Some are long. A failed `cc` gave a paragraph about how `cc` works before anything about the case at hand.

## To do

Each message can be had from a file of a few lines. They would make a good regression test.
