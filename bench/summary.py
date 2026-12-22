#!/usr/bin/env python3
"""usage: bench/summary.py raw/FILE.txt  — the fastest and the median time of each test, in ms."""
import collections
import statistics
import sys

times, results = collections.defaultdict(list), collections.defaultdict(set)
for line in open(sys.argv[1]):
    p = line.split()
    if p and p[0] == "RUN":
        times[p[2], p[1]].append(int(p[4]) / 1000)
        results[p[2]].add(p[3])
builds = list(dict.fromkeys(b for _, b in times))
print("| Test |", " | ".join(builds), "|\n|---|" + "---|" * len(builds))
for test in dict.fromkeys(t for t, _ in times):
    if len(results[test]) != 1:
        sys.exit(f"{test}: the builds disagree: {results[test]}")
    cells = [f"{min(t):.1f} ({statistics.median(t):.1f})" if (t := times[test, b]) else "" for b in builds]
    print("|", test, "|", " | ".join(cells), "|")
