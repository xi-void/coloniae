"""Build an offline M017 review from two private visual_matrix exports.
Usage: python3 tools/terrain_gallery.py previous revised new-gallery
Only use private output paths outside the checkout. Requires Pillow.
"""
import filecmp
import shutil
import sys
from pathlib import Path

from PIL import Image

previous, revised, out = map(Path, sys.argv[1:])
controls = sorted(revised.glob("*-gold.ppm"))
if len(controls) != 118:
    raise SystemExit(f"Incomplete capture set ({len(controls)} cameras)")

# Validate the private inputs before creating a gallery, so a failed
# comparison can be retried with the same unused destination.
reports = [revised / f"session-{i}.csv" for i in (0, 1, 4)]
images = []
for capture in controls:
    stem = capture.name.removesuffix("-gold.ppm")
    if not filecmp.cmp(previous / capture.name, capture, shallow=False):
        raise SystemExit(f"Gold mismatch at {stem}")
    for tag in ("gold", "prior", "cozy", "coverage", "terrain"):
        source = previous / f"{stem}-cozy.ppm" if tag == "prior" else revised / f"{stem}-{tag}.ppm"
        with Image.open(source) as image:
            if image.size != (854, 480):
                raise SystemExit(f"Unexpected resolution at {source}")
            image.load()
        images.append((source, f"{stem}-{tag}.png"))
for report in reports:
    if not report.is_file():
        raise SystemExit(f"Missing encounter report {report}")

out.mkdir()
frames = out / "frames"
frames.mkdir()
for source, name in images:
    with Image.open(source) as image:
        image.save(frames / name, compress_level=2)
for report in reports:
    shutil.copyfile(report, out / report.name)
shutil.copyfile(Path(__file__).with_name("terrain_gallery.html"), out / "index.html")
print(f"{len(controls)} identical Gold controls, {len(images)} lossless captures")
