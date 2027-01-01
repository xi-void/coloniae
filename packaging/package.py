"""Build playtest archives locally. Never edit the index or publish."""
import argparse
import gzip
import hashlib
import io
import json
import os
from pathlib import Path
import subprocess
import sys
import tarfile
import tomllib
import urllib.request
import zipfile

ROOT = Path(__file__).resolve().parents[1]
DIST = ROOT / "dist"
VERSION = tomllib.loads((ROOT / "Cargo.toml").read_text("utf-8"))["package"]["version"]
PREFIX = f"coloniae-{VERSION}"
SDL = "https://github.com/libsdl-org/SDL/releases/download/release-2.32.10/SDL2-2.32.10-win32-x64.zip"
SDL_HASH = "6cf9706eefd0a4a06dc764007934d428afaf029fabdd408a9e646048c91e18fb"
SDL_SOURCE = "https://github.com/libsdl-org/SDL/releases/download/release-2.32.10/SDL2-2.32.10.tar.gz"
SDL_SOURCE_HASH = "5f5993c530f084535c65a6879e9b26ad441169b3e25d789d83287040a9ca5165"
GUIDES = ("QUICKSTART-EN.txt", "SCHNELLSTART-DE.txt", "PLAYTEST.txt", "KNOWN-ISSUES.txt")


def output(*args):
    return subprocess.check_output(args, cwd=ROOT, text=True, encoding="utf-8").strip()


def read(path):
    if path.is_symlink() or not path.is_file():
        raise ValueError(f"Expected regular file {path}")
    return path.read_bytes()


def checksum(data):
    return hashlib.sha256(data).hexdigest()


def source_index():
    """Keep exact, independently downloadable sources beside the binaries."""
    lines = [f"Coloniae II {VERSION} (GPL-3.0-only)",
             f"https://github.com/xi-void/coloniae/releases/download/v{VERSION}/{PREFIX}-source.tar.gz",
             "See docs/PLAYTEST_BUILD.md in that archive for build instructions.",
             "", "Optional Windows SDL2 runtime source (SHA-256 and URL)",
             f"{SDL_SOURCE_HASH}  {SDL_SOURCE}", "",
             "Cargo.lock source archives for all targets (SHA-256 and URL)",
             "Use cargo fetch --locked to retrieve these packages."]
    for package in tomllib.loads(read(ROOT / "Cargo.lock").decode())["package"]:
        if "source" not in package:
            continue
        if package["source"] != "registry+https://github.com/rust-lang/crates.io-index":
            raise ValueError(f"Review source distribution for {package['name']}")
        name, version = package["name"], package["version"]
        url = f"https://static.crates.io/crates/{name}/{name}-{version}.crate"
        lines.append(f"{package['checksum']}  {url}")
    return ("\n".join(lines) + "\n").encode()


def sources():
    # Include working tree changes before the first tag. No Git history, local
    # profiles, captures, optional artwork, reference trees or map fixtures.
    paths = ["Cargo.toml", "Cargo.lock", "LICENSE", "README.md",
             "host/gl/Cargo.toml", "locales/en.toml", "locales/de.toml",
             "src/assets/academy.png", "src/assets/academy-map.png", "src/assets/academy-frame.png",
             "packaging/package.py", "packaging/coloniae.desktop",
             "packaging/notices/Academy.txt", "packaging/notices/SDL2.txt",
             "packaging/notices/MinGW-w64.txt",
             ".github/workflows/playtest.yml", ".github/ISSUE_TEMPLATE/bug-report.md",
             ".github/ISSUE_TEMPLATE/gameplay.md"]
    paths.extend("packaging/" + name for name in GUIDES)
    for folder, pattern in [("src", "*.rs"), ("host/gl/src", "*.rs"), ("examples", "*.rs"),
                            ("tests", "*.rs")]:
        paths.extend(p.relative_to(ROOT).as_posix() for p in (ROOT / folder).rglob(pattern))
    paths.extend("docs/" + name + ".md" for name in (
        "PLAYER_GUIDE", "EXAMPLES", "PLAYTEST_BUILD", "PLAYTEST_RELEASE", "NATIVE_CAMPAIGNS",
        "NATIVE_SAVES", "MIGRATION", "DEVIATIONS", "KNOWN_ISSUES", "TESTING", "MILESTONES"))
    result = {"SOURCES.txt": source_index()}
    for name in paths:
        path = ROOT / name
        if not path.resolve().is_relative_to(ROOT) or any(p.is_symlink() for p in path.parents):
            raise ValueError(f"Unsafe input {name}")
        result[name] = read(path)
    return result


def notices(meta, windows):
    # Include build dependencies too. Keep authors' complete license texts,
    # including fontdue's nested notices and unicode-ident's Unicode terms.
    packages = [p for p in meta["packages"] if p["source"]]
    result = {"SOURCES.txt": source_index(),
              "licenses/Academy.txt": read(ROOT / "packaging/notices/Academy.txt")}
    index = ["Coloniae II " + VERSION, "Engine and presentation crate: GPL-3.0-only (LICENSE).",
             "Military Academy artwork: licenses/Academy.txt",
             "Matching engine and dependency sources: SOURCES.txt",
             "Original game data and external campaigns are supplied separately.",
             "Cargo dependencies for this target (including build and test dependencies)", ""]
    for p in sorted(packages, key=lambda p: p["id"]):
        label = f'{p["name"]}-{p["version"]}'
        index.append(f'{label}  {p["license"]}  https://crates.io/crates/{p["name"]}/{p["version"]}')
        folder = Path(p["manifest_path"]).parent
        files = [f for f in folder.iterdir() if f.is_file() and
                 f.name.lower().startswith(("license", "licence", "copyright", "notice", "copying"))]
        if (folder / "licenses").is_dir():
            files.extend(f for f in (folder / "licenses").rglob("*") if f.is_file())
        if not files:
            if p["name"] != "winapi-x86_64-pc-windows-gnu":
                raise ValueError(f"No notices for {label}")
            index.append("  Copyright © 2016–2018 winapi-rs developers. See winapi-0.3.9 licenses.")
        for f in files:
            result[f"licenses/{label}/{f.relative_to(folder).as_posix()}"] = read(f)
    rust = Path(output("rustc", "--print", "sysroot")) / "share/doc/rust"
    copyright_file = rust / "COPYRIGHT-library.html"
    if not copyright_file.is_file():
        copyright_file = rust / "COPYRIGHT.html"
    result["licenses/rust/" + copyright_file.name] = read(copyright_file)
    for path in (rust / "licenses").glob("*.txt"):
        result["licenses/rust/licenses/" + path.name] = read(path)
    revision = output("rustc", "-vV").split("commit-hash: ")[1].splitlines()[0]
    index += ["", output("rustc", "-V"), "Standard library notices in licenses/rust/.",
              f"https://github.com/rust-lang/rust/tree/{revision}/library"]
    if windows:
        index += ["SDL2 2.32.10 for Windows x64, unmodified (zlib).", SDL,
                  "MinGW-w64 and GCC runtime notices apply to GNU builds.",
                  "See licenses/MinGW-w64.txt and licenses/rust/licenses/GCC-exception-3.1.txt."]
        for name in ["MinGW-w64.txt", "SDL2.txt"]:
            result["licenses/" + name] = read(ROOT / "packaging/notices" / name)
    result["THIRD-PARTY.txt"] = ("\n".join(index) + "\n").encode()
    return result


def runtime(local):
    if local:
        payload = read(local)
    else:
        with urllib.request.urlopen(SDL, timeout=60) as response:
            payload = response.read(4 * 1024 * 1024)
    if checksum(payload) != SDL_HASH:
        raise ValueError("Unexpected SDL2 upstream archive digest")
    with zipfile.ZipFile(io.BytesIO(payload)) as z:
        return {name: z.read(name) for name in ["SDL2.dll", "README-SDL.txt"]}


def binary(platform, args):
    windows = platform == "windows"
    host = output("rustc", "-vV").split("host: ")[1].splitlines()[0]
    target = ("x86_64-pc-windows-gnu" if sys.platform != "win32" else host) if windows else "x86_64-unknown-linux-gnu"
    if target not in ("x86_64-pc-windows-gnu", "x86_64-pc-windows-msvc", "x86_64-unknown-linux-gnu"):
        raise ValueError("Use an x86_64 Rust toolchain")
    flags = [] if target == host else ["--target", target]
    env = os.environ.copy()
    if any(k in env for k in ("RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "CARGO_BUILD_RUSTFLAGS",
                               "CARGO_TARGET_" + target.upper().replace("-", "_") + "_RUSTFLAGS")):
        raise ValueError("Unset custom Rust flags before packaging")
    if target.endswith("msvc"):
        env["CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS"] = "-C target-feature=+crt-static"
        flags = ["--target", target]
    subprocess.run(["cargo", "build", "-q", "--release", "--locked", "--bin", "coloniae", *flags],
                   cwd=ROOT, check=True, env=env)
    meta = json.loads(output("cargo", "metadata", "--locked", "--format-version", "1",
                             "--filter-platform", target))
    directory = Path(meta["target_directory"])
    if flags:
        directory /= target
    name = "coloniae.exe" if windows else "coloniae"
    result = {name: read(directory / "release" / name), "LICENSE": read(ROOT / "LICENSE")}
    result.update(notices(meta, windows))
    for guide in GUIDES:
        result[guide] = read(ROOT / "packaging" / guide)
    if windows:
        result.update(runtime(args.sdl))
    else:
        result["coloniae.desktop"] = read(ROOT / "packaging/coloniae.desktop")
    return result


def archive(label, files):
    name = PREFIX + "-" + label
    windows = label.startswith("windows")
    dest = DIST / (name + (".zip" if windows else ".tar.gz"))
    temp = dest.with_suffix(".tmp")
    if windows:
        with zipfile.ZipFile(temp, "w") as z:
            for path, data in sorted(files.items()):
                z.writestr(zipfile.ZipInfo(name + "/" + path), data, zipfile.ZIP_DEFLATED)
    else:
        with temp.open("wb") as stream, gzip.GzipFile("", "wb", fileobj=stream, mtime=0) as gz:
            with tarfile.open(fileobj=gz, mode="w") as tar:
                for path, data in sorted(files.items()):
                    item = tarfile.TarInfo(name + "/" + path)
                    item.size = len(data)
                    item.mode = 0o755 if path == "coloniae" else 0o644
                    tar.addfile(item, io.BytesIO(data))
    temp.replace(dest)
    return dest


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("platform", choices=["all", "linux", "windows", "source"])
    parser.add_argument("--sdl", type=Path, help="Local copy of the exact official SDL2 x64 ZIP")
    args = parser.parse_args()
    DIST.mkdir(exist_ok=True)
    platforms = ["linux", "windows", "source"] if args.platform == "all" else [args.platform]
    for platform in platforms:
        if platform == "source":
            archive(platform, sources())
        else:
            archive(platform + "-x86_64", binary(platform, args))
    lines = []
    for suffix in ("linux-x86_64.tar.gz", "windows-x86_64.zip", "source.tar.gz"):
        path = DIST / f"{PREFIX}-{suffix}"
        if path.exists():
            lines.append(f"{checksum(read(path))}  {path.name}\n")
    (DIST / "SHA256SUMS").write_text("".join(lines), encoding="ascii", newline="\n")


if __name__ == "__main__":
    main()
