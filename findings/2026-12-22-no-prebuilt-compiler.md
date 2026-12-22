---
title: There is no official prebuilt compiler, so the first hello world takes hours
kind: install
impact: high
status: reproduced
upstream: documented
found: 2026-12-22
---

## What happens

The only way to get Rattle is to bootstrap it. The README asks for x86-64 Linux with AVX2, 32 GiB of memory and four to six hours on 12 cores.

Ours took **2 h 18 min** on a Ryzen 7 7800X3D (16 threads, 28 GB given to WSL2, 16 GB of swap). Stages 4 and 5 were identical, as the script checks. The checkout then takes 8.4 GB.

The first proved hello world took another 3 min 18 s, nearly all of it to check the logic and the standard library.

## Why it matters

Someone with a Mac or an ordinary laptop can't try the language at all. Most people who read about it will stop here.

## Suggestion

- Publish the binary of each release with its SHA-256. If the bootstrap gives the same bytes on every machine, anyone who doubts it can rebuild and compare. Ours is `f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0`, from commit `3237c1496`.
- Publish the checked logic and library too, or a container image with everything.

## Workaround

Other people have published the compiler that they built from this commit, such as [CS21B043](https://github.com/CS21B043/rattle-bench/releases/tag/rattle-3237c1496) and [Decryptu](https://github.com/Decryptu/rattle-prebuilt/releases). CS21B043 gives the same SHA-256 as ours, and lists more independent builds that match. They are unofficial and unsigned, so compare the hash. We haven't tried them.
