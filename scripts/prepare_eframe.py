#!/usr/bin/env python3
"""Materialise the patched eframe tree in local/eframe.

The crate archive comes from Cargo's registry cache when present; otherwise it
is downloaded from crates.io and checked against the pinned SHA-256. The
patched tree is git-ignored and rebuilt from the pristine crate on every run.
"""
import argparse
import hashlib
import io
import os
import shutil
import subprocess
import tarfile
import tempfile
import urllib.request
from pathlib import Path

VERSION = "0.37.0"
CRATE_NAME = f"eframe-{VERSION}"
CRATE_URL = (
    f"https://static.crates.io/crates/eframe/{CRATE_NAME}.crate"
)
CRATE_SHA256 = (
    "9c5642501a65ca657d05f00c643a5c14ff2346cb3818032bfe23d58e1f8e5f84"
)


def cached_crate() -> Path | None:
    cargo_home = Path(
        os.environ.get("CARGO_HOME") or Path.home() / ".cargo"
    )
    cache = cargo_home / "registry" / "cache"
    if not cache.is_dir():
        return None
    matches = sorted(cache.glob(f"*/{CRATE_NAME}.crate"))
    return matches[0] if matches else None


def crate_bytes() -> bytes:
    path = cached_crate()
    if path is not None:
        data = path.read_bytes()
    else:
        request = urllib.request.Request(
            CRATE_URL, headers={"User-Agent": "thunet-build"}
        )
        with urllib.request.urlopen(request, timeout=60) as response:
            data = response.read()
    digest = hashlib.sha256(data).hexdigest()
    if digest != CRATE_SHA256:
        raise SystemExit(
            f"{CRATE_NAME}.crate: sha256 {digest} does not match "
            f"the pinned {CRATE_SHA256}"
        )
    return data


def extract_crate(data: bytes, parent: Path) -> Path:
    with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as tar:
        tar.extractall(parent, filter="data")
    crate = parent / CRATE_NAME
    if not crate.is_dir():
        raise SystemExit(
            f"{CRATE_NAME}.crate has no {CRATE_NAME}/ directory"
        )
    return crate


def apply_patch(crate: Path, patch: Path, check_only: bool) -> None:
    command = ["git", "apply", "--whitespace=nowarn"]
    if check_only:
        command.append("--check")
    command.append(str(patch))
    subprocess.run(command, cwd=crate, check=True)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--check-only",
        action="store_true",
        help=(
            "verify the patch applies to a pristine crate without writing "
            "local/eframe"
        ),
    )
    args = parser.parse_args()

    repo = Path(__file__).resolve().parents[1]
    patch = (
        repo / "patches" / f"{CRATE_NAME}-hidden-visibility.patch"
    )
    if not patch.is_file():
        raise SystemExit(f"missing patch: {patch}")

    dest = repo / "local" / "eframe"
    dest.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=dest.parent) as tmp:
        crate = extract_crate(crate_bytes(), Path(tmp))
        apply_patch(crate, patch, args.check_only)
        if args.check_only:
            print(
                f"{patch.relative_to(repo)} applies cleanly to {CRATE_NAME}"
            )
            return 0
        if dest.exists():
            shutil.rmtree(dest)
        shutil.move(str(crate), str(dest))

    print(
        f"prepared {dest.relative_to(repo)} "
        f"({CRATE_NAME} + {patch.name})"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
