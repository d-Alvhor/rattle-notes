---
title: The bootstrap needs GNU tools but doesn't check for them, and Ubuntu 26.04 doesn't use GNU's by default
kind: install
impact: low
status: open question
upstream: partly documented
found: 2026-12-22
---

## What happens

The README asks for the GNU command line tools, with coreutils 8.31 or later. Ubuntu 26.04 LTS uses uutils, a rewrite in Rust, for `ls`, `cp`, `sort` and the rest. `bootstrap.sh` doesn't look at which one it has.

## What we don't know

Whether the bootstrap really fails with uutils. We didn't try: we put the GNU tools first in `PATH` from the start, and it passed.

## Suggestion

Check the tools at the start of the script and stop with a clear message, since a failure could otherwise come hours later. If uutils works, say so in the README.

## Workaround

Ubuntu 26.04 also ships GNU's versions as `/usr/bin/gnu*`. Make a folder of links without the prefix and put it first in `PATH`, only for the build.
