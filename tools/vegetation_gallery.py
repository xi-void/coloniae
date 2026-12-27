"""Build the private offline field guide. Never put its output in the checkout."""
import csv
import json
import re
import shutil
import subprocess
import sys
import tomllib
from pathlib import Path

before, after, out = map(Path, sys.argv[1:])
media = out / "media"
art = media / "vegetation"
pack = Path("visuals/cozy")
if not art.resolve().is_relative_to(out.resolve()):
    raise SystemExit("Gallery artwork must stay inside the review directory")
art.mkdir(parents=True, exist_ok=True)
with (out / "registry.csv").open() as f:
    registry = {name: [word, group] for name, word, group in csv.reader(f)}
names = [name for name, (_, group) in registry.items() if group == "Trees"]
categories = list(dict.fromkeys(group for _, group in registry.values()))
with (pack / "profile.toml").open("rb") as f:
    resources = tomllib.load(f).get("resource", [])
sheets = {}
for res in resources:
    role = res["id"].removeprefix("greenland.")
    if role.split(".")[0] not in registry:
        continue
    # This tool only packages the independent local vegetation sheets.
    # Never use an arbitrary manifest path as an output filename.
    name = res["image"]
    if not re.fullmatch(r"vegetation/[a-z0-9_-]+\.png", name):
        raise SystemExit(f"Unexpected vegetation sheet path for {role}")
    source = pack / name
    dest = art / source.name
    if (res.get("origin") != "independent" or dest.is_symlink()
            or not source.resolve().is_relative_to(pack.resolve())):
        raise SystemExit(f"Expected independent in-pack artwork for {role}")
    sheets[role] = res
    shutil.copyfile(source, dest)

for name in ["start", "forest", "edge", "industry"]:
    for tag, folder, version in [
        ("before", before, "cozy"), ("after", after, "cozy"), ("gold", after, "gold")
    ]:
        subprocess.run(["convert", folder / f"{name}-100-{version}.ppm",
                        media / f"{name}-{tag}.png"], check=True)

def bindings(path):
    with path.open() as f:
        return [r for r in csv.DictReader(f) if r["row"] == "resource"
                and r["texture_set"] == "0" and r["category"] in categories]

rows = bindings(out / "inventory.csv")
if not rows:
    raise SystemExit("Missing Greenland vegetation inventory")
encounters = set()
for scene in ["0", "1", "4"]:
    for row in bindings(after / f"session-{scene}.csv"):
        if row["encountered"] == "true":
            encounters.add(row["logical_id"])
for row in rows:
    row["encountered"] = row["logical_id"] in encounters

with (out / "vegetation.csv").open("w") as f:
    writer = csv.DictWriter(f, fieldnames=rows[0].keys())
    writer.writeheader()
    writer.writerows(dict(r, encountered=str(r["encountered"]).lower()) for r in rows)

def timeline(name):
    result = []
    for line in (out / f"{name}.log").read_text().splitlines():
        if line.startswith("frame "):
            _, frame, _, tick, _, word = line.split()
            result.append([int(frame), int(tick), word])
    return result

data = dict(registry=registry, names=names, sheets=sheets, categories=categories, rows=rows,
            forestry=timeline("forestry"), harvest=timeline("harvest"))
html = Path(__file__).with_suffix(".html").read_text()
(out / "index.html").write_text(html.replace("/*DATA*/", json.dumps(data).replace("<", "\\u003c")))
