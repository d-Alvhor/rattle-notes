#!/usr/bin/env python3
"""Checks the findings and writes their table into README.md. With --check, only checks."""
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
ALLOWED = {
    "kind": ["soundness", "performance", "diagnostics", "ergonomics", "docs", "install", "missing"],
    "impact": ["high", "medium", "low"],
    "status": ["reproduced", "observed", "open question", "resolved"],
    "upstream": ["documented", "partly documented", "not found in docs"],
}
START, END = "<!-- findings -->", "<!-- /findings -->"


def read(path):
    parts = path.read_text().split("---\n", 2)
    if len(parts) != 3 or parts[0]:
        sys.exit(f"{path.name}: no front matter")
    fields = dict(line.split(": ", 1) for line in parts[1].splitlines())
    for name in ["title", "found", *ALLOWED]:
        if name not in fields:
            sys.exit(f"{path.name}: no `{name}`")
    for name, values in ALLOWED.items():
        if fields[name] not in values:
            sys.exit(f"{path.name}: `{name}: {fields[name]}` isn't one of {values}")
    if not path.name.startswith(fields["found"] + "-"):
        sys.exit(f"{path.name}: the name doesn't start with the date in `found`")
    return fields


def main():
    found = [(read(path), path) for path in sorted((ROOT / "findings").glob("*.md"))]
    found.sort(key=lambda item: (ALLOWED["impact"].index(item[0]["impact"]), item[0]["kind"], item[1].name))
    rows = ["| Finding | Kind | Impact | Status | In Rattle's docs? |", "|---|---|---|---|---|"]
    for f, path in found:
        docs = {"documented": "Yes", "partly documented": "Partly", "not found in docs": "Not found"}[f["upstream"]]
        rows.append(f"| [{f['title']}](findings/{path.name}) | {f['kind']} | {f['impact']} | {f['status']} | {docs} |")
    readme = ROOT / "README.md"
    text = readme.read_text()
    before, rest = text.split(START, 1)
    after = rest.split(END, 1)[1]
    new = f"{before}{START}\n" + "\n".join(rows) + f"\n{END}{after}"
    if "--check" in sys.argv:
        sys.exit("README.md is out of date: run tools/index.py" if new != text else 0)
    readme.write_text(new)
    print(f"{len(found)} findings")


main()
