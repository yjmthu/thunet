#!/usr/bin/env bash
# Build the Arch Linux package (`.pkg.tar.zst`).
#
# The package is assembled here with tar and zstd rather than makepkg: the task
# runs in the pixi environment on any Linux host and in CI on Ubuntu, where
# neither makepkg nor an Arch userland exists. The file list and dependency
# names mirror the .deb in Cargo.toml (`[package.metadata.deb]`), with Arch's
# paths for the zsh completion and the license.
#
# The version comes from Cargo.toml unless one is passed explicitly, and the
# architecture follows the machine (`x86_64` or `aarch64`):
#     pixi run -e package pacman
#     bash scripts/build_pacman.sh 0.2.0
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

version="${1:-}"
if [ -z "$version" ]; then
  version="$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n1)"
fi
if [ -z "$version" ]; then
  echo "cannot read version from Cargo.toml; pass one as the first argument" >&2
  exit 1
fi

# Arch names the architecture after the machine, not Debian's amd64/arm64.
case "$(uname -m)" in
  x86_64|amd64) arch=x86_64 ;;
  aarch64|arm64) arch=aarch64 ;;
  *)
    echo "unsupported machine type $(uname -m)" >&2
    exit 1
    ;;
esac

stage="dist/pacman"
archive="dist/thunet-$version-1-$arch.pkg.tar.zst"

rm -rf "$stage"
mkdir -p "$stage"

install -Dm755 target/release/thunet \
  "$stage/usr/bin/thunet"
install -Dm644 assets/thunet.service \
  "$stage/usr/lib/systemd/system/thunet.service"
install -Dm644 assets/thunet.desktop \
  "$stage/usr/share/applications/thunet.desktop"
install -Dm644 assets/thunet.svg \
  "$stage/usr/share/icons/hicolor/scalable/apps/thunet.svg"
install -Dm644 assets/completions/thunet.bash \
  "$stage/usr/share/bash-completion/completions/thunet"
# Debian keeps zsh completions under vendor-completions; Arch's zsh reads
# site-functions.
install -Dm644 assets/completions/_thunet \
  "$stage/usr/share/zsh/site-functions/_thunet"
install -Dm644 assets/completions/thunet.fish \
  "$stage/usr/share/fish/vendor_completions.d/thunet.fish"
install -Dm644 LICENSE \
  "$stage/usr/share/licenses/thunet/LICENSE"
install -Dm644 README.md \
  "$stage/usr/share/doc/thunet/README.md"
# pacman runs the lifecycle hooks from `.INSTALL` (upgrade quit/restore and
# removal cleanup), the same logic the .deb keeps in packaging/debian/.
install -Dm644 packaging/arch/install \
  "$stage/.INSTALL"

# Installed size is the sum of the payload files in bytes; pacman shows it in
# `pacman -Qi` and uses it for the free-space estimate.
size="$(find "$stage/usr" -type f -printf '%s\n' \
  | awk '{ total += $1 } END { print total }')"

# Arch package names for the .deb dependency list: glibc covers libc6, libglvnd
# covers libgl1 + libegl1, gtk3 pulls in glib2 and gdk-pixbuf2, wayland is
# libwayland-client0, libayatana-appindicator provides the dlopen()ed
# libayatana-appindicator3, and polkit provides pkexec.
cat > "$stage/.PKGINFO" <<EOF
pkgname = thunet
pkgbase = thunet
pkgver = $version-1
pkgdesc = Minimal THUnet / SRun3K portal client (login, logout, status)
url = https://github.com/yjmthu/thunet
builddate = $(date +%s)
packager = THUnet contributors
size = $size
arch = $arch
license = MIT
depend = fontconfig
depend = glibc
depend = gtk3
depend = libayatana-appindicator
depend = libglvnd
depend = libx11
depend = libxcursor
depend = libxi
depend = libxkbcommon
depend = libxkbcommon-x11
depend = libxrandr
depend = polkit
depend = wayland
EOF

# The archive entries are owned by root: pacman restores ownership from the
# package, so building as an ordinary user must not leak its uid into them.
# zstd runs from the shell instead of `tar --zstd`: the AppArmor `tar` profile
# shipped by the `apparmor` package on Arch only lets tar execute programs
# under /usr/bin and /opt, so tar cannot spawn the zstd inside the pixi
# environment.
tar --owner=root:0 --group=root:0 -C "$stage" -cf - .PKGINFO .INSTALL usr \
  | zstd -q -f -o "$archive"

echo "built $archive"
