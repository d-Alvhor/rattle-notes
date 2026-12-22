---
title: Nothing warns you when a verified program runs on a kernel outside the model
kind: soundness
impact: medium
status: observed
upstream: documented
found: 2026-12-22
---

## What happens

The theorem assumes a kernel that behaves as Linux 6.18 intends. The threat model says so, and also that "nothing checks these assumptions at run time".

Two common places are outside it:

- WSL2, which has kernel 6.6.87 on our machine.
- GitHub's hosted runners, whose published images list a `7.0.0-azure` kernel.

Our verified programs run well on WSL2. We have not run them on GitHub's runners.

## Why it matters

A project that publishes "formally verified" results from GitHub Actions is making a claim that the theorem doesn't cover. The proof of the algorithm still holds. What is lost is the last step, from machine code to the real machine.

## Suggestion

A small command, such as `rattle check-host`, that compares the processor and kernel with what the model assumes and lists each difference. The documentation could also say which system calls the model relies on, so that a user can judge whether a kernel difference matters to their program.

## Workaround

Record `uname -r` and the processor next to every verified result that you publish.
