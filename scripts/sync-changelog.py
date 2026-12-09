#!/usr/bin/env python3
"""Publish every CHANGELOG.md release from 0.70.13 up to the in-app changelog feed.

The launcher reads https://galaclient.com/api/oneclient/changelog.json, which nexusvps serves from
/opt/stsstudio/gala_changelogs_full.json (newest first, [{"version", "body"}]). Entries already in the
feed are replaced by the CHANGELOG.md text, entries missing from it are added.

usage: sync-changelog.py [--dry-run]     (run from anywhere; talks to the `nexusvps` ssh host)
"""
import json
import re
import subprocess
import sys
from pathlib import Path

REMOTE = "/opt/stsstudio/gala_changelogs_full.json"
FIRST = (0, 70, 13)
changelog = Path(__file__).resolve().parent.parent / "CHANGELOG.md"


def vkey(version: str):
    return tuple(int(p) for p in re.findall(r"\d+", version.split("-")[0]))


def parse():
    entries, version, lines = {}, None, []
    for line in changelog.read_text().splitlines():
        m = re.match(r"^## (\d+\.\d+\.\d+)\s*$", line)
        if m:
            if version:
                entries[version] = "\n".join(lines).strip()
            version, lines = m.group(1), []
        elif version:
            lines.append(line)
    if version:
        entries[version] = "\n".join(lines).strip()
    return {v: b for v, b in entries.items() if vkey(v) >= FIRST}


def main():
    ours = parse()
    live = json.loads(subprocess.check_output(["ssh", "nexusvps", f"cat {REMOTE}"]))
    merged = {e["version"]: e["body"] for e in live}
    merged.update(ours)
    feed = [{"version": v, "body": merged[v]} for v in sorted(merged, key=vkey, reverse=True)]
    print(f"{len(live)} live entries -> {len(feed)}; synced: {', '.join(sorted(ours, key=vkey, reverse=True))}")
    if "--dry-run" in sys.argv:
        return
    subprocess.run(["ssh", "nexusvps", f"cp {REMOTE} {REMOTE}.bak-$(date +%s) && cat > {REMOTE}"],
                   input=json.dumps(feed, indent=2, ensure_ascii=False).encode(), check=True)
    print("published")


main()
