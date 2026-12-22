---
title: O3 can use a profile of your program, but there is no tool to make one
kind: missing
impact: medium
status: observed
upstream: documented
found: 2026-12-22
---

## What happens

`rattle build -O3 --profile FILE`, or `profile` in a `rattle_binary`, uses what ran the last time to choose what to inline, what to keep in registers and how to order the code. The backend's README says "There is no tool yet that makes a profile of your own program, only one for the compiler's".

So the option can't be used outside the compiler, unless you write the file yourself.

## Why it matters

rustc and gcc can both do this. It would help most in code with many branches that are hard to guess.

## Suggestion

Make the compiler's own tool, `tools/profile`, work for any program.
