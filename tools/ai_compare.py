#!/usr/bin/env python3
"""Pair two M016 summary CSVs, or merge a longer run after checking its prefix."""
import argparse
import csv
import sys
from pathlib import Path

KEY = ("case", "seed", "tick", "player")
DEFAULT = "output,ready,sites,land,strength,attacks,lost,defeated,quiet_ticks,paths,nodes"


def read(path):
    rows = {}
    with path.open(newline="") as src:
        reader = csv.DictReader(src)
        for row in reader:
            if None in row or None in row.values():
                raise ValueError(f"{path} malformed row {reader.line_num}")
            key = tuple(row[name] for name in KEY)
            if key in rows:
                raise ValueError(f"{path} duplicate {key}")
            rows[key] = row
        if not rows:
            raise ValueError(f"{path} contains no snapshots")
        return reader.fieldnames, rows


def extend(base, extra):
    """Require complete matches and an identical prefix before appending samples."""
    matches = {key[:2] for key in extra}
    rosters = {}
    end = {}
    for key, row in base.items():
        match = key[:2]
        if match not in matches:
            continue
        if row != extra.get(key):
            raise ValueError(f"missing or divergent prefix {key}")
        rosters.setdefault(match, set()).add(key[3])
        end[match] = max(int(key[2]), end.get(match, 0))
    snapshots = {}
    for key, row in extra.items():
        match = key[:2]
        if match not in rosters:
            raise ValueError(f"unknown match {match}")
        if key not in base and int(key[2]) <= end[match]:
            raise ValueError(f"unexpected earlier snapshot {key}")
        crc, players = snapshots.setdefault(key[:3], (row["crc32"], set()))
        if crc != row["crc32"]:
            raise ValueError(f"inconsistent state hashes at {key[:3]}")
        players.add(key[3])
    for sample, (_, players) in snapshots.items():
        if players != rosters[sample[:2]]:
            raise ValueError(f"incomplete or changed roster at {sample}")
    return base | extra


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path)
    parser.add_argument("candidate", type=Path)
    opts = parser.add_mutually_exclusive_group()
    opts.add_argument("--extend", action="store_true", help="emit combined summary CSV")
    opts.add_argument("--columns", default=DEFAULT, help="comma-separated fields to pair")
    args = parser.parse_args()
    try:
        fields, base = read(args.baseline)
        other, candidate = read(args.candidate)
    except (OSError, ValueError, csv.Error, KeyError) as error:
        parser.error(str(error))
    if fields != other:
        parser.error("schemas differ")
    out = csv.writer(sys.stdout, lineterminator="\n")
    if args.extend:
        try:
            combined = extend(base, candidate)
        except (ValueError, KeyError) as error:
            parser.error(str(error))
        out.writerow(fields)
        out.writerows(row.values() for row in combined.values())
        return
    columns = args.columns.split(",")
    if not set(columns) <= set(fields):
        parser.error("unknown column")
    out.writerow([*KEY, "pair", *[name + suffix for name in columns
                                for suffix in ("_base", "_candidate")]])
    for key in base | candidate:
        a, b = base.get(key, {}), candidate.get(key, {})
        status = "both" if a and b else ("base_only" if a else "candidate_only")
        out.writerow([*key, status, *[r.get(name, "") for name in columns for r in (a, b)]])


if __name__ == "__main__":
    main()
