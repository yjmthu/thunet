#!/usr/bin/env bash
# Build the Fedora/RPM package (`.rpm`) with cargo-generate-rpm.
#
# The metadata - file list, Fedora Requires and the %pre/%post/%preun/%postun
# scriptlets - lives in Cargo.toml under `[package.metadata.generate-rpm]` and
# packaging/rpm/. cargo-generate-rpm builds the RPM in Rust, so neither
# rpmbuild nor a Fedora host is needed; `release` has already produced the
# binary and stripped the conda rpath.
#
# The version comes from Cargo.toml unless one is passed explicitly, and the
# architecture (x86_64 or aarch64) follows the machine:
#     pixi run -e package rpm
#     bash scripts/build_rpm.sh 0.2.0
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

# `--output dist` is only treated as a directory when it already exists; create
# it first or cargo-generate-rpm writes a file literally named dist.
mkdir -p dist

version="${1:-}"
if [ -n "$version" ]; then
  cargo generate-rpm --output dist --set-metadata "version = \"$version\""
else
  cargo generate-rpm --output dist
fi
