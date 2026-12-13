#!/usr/bin/env bash
# Builds a release's Arch packages (sudomail-bin, the PKGBUILD's) and Sudomail's pacman
# repositories from them, all signed: one for x86_64 and one for aarch64 (Arch Linux ARM).
#
#   scripts/arch-repo.sh <folder with sudomail-<version>-linux-{x86_64,aarch64}.tar.gz> <output folder>
#
# Run as root on Arch Linux (the publish job runs it in the official archlinux container,
# x86_64): makepkg runs as a user of its own. The package only copies the release's files,
# so the aarch64 one is made here too (makepkg with CARCH=aarch64), and no Arch Linux ARM
# image (none is official) ever sees the key. The repositories are sudomail.app/arch/<arch>:
# the website sends sudomail.db and its signature to the newest GitHub Release that has them,
# and the package to its own release. Written to the output folder, as the release assets,
# for each <arch>:
#
#   arch-<arch>-sudomail.db, arch-<arch>-sudomail.db.sig,
#   sudomail-bin-<version>-1-<arch>.pkg.tar.zst, sudomail-bin-<version>-1-<arch>.pkg.tar.zst.sig
#
# The signing key is the APT repository's, from SUDOMAIL_APT_SIGNING_KEY (an armored secret
# key), imported into a GnuPG folder of its own that is deleted after.
set -euo pipefail

if [ $# -ne 2 ]; then
  echo "usage: $0 <packages folder> <output folder>" >&2
  exit 2
fi
here="$(cd "$(dirname "$0")" && pwd)"
packages="$(cd "$1" && pwd)"
mkdir -p "$2"
out="$(cd "$2" && pwd)"
: "${SUDOMAIL_APT_SIGNING_KEY:?SUDOMAIL_APT_SIGNING_KEY is not set}"

found=("$packages"/sudomail-*-linux-x86_64.tar.gz)
if [ ! -f "${found[0]}" ] || [ "${#found[@]}" -ne 1 ]; then
  echo "need exactly one sudomail-<version>-linux-x86_64.tar.gz in $packages" >&2
  exit 1
fi
tarball="${found[0]}"
version="$(basename "$tarball")"
version="${version#sudomail-}"
version="${version%-linux-x86_64.tar.gz}"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
chmod 755 "$work"

pacman -Sy --needed --noconfirm --quiet fakeroot >/dev/null

# The packages, as `makepkg -si` with the release's PKGBUILD makes them, from the tarballs
# here (makepkg checks their SHA-256s). Their dependencies are needed only to install them.
id -u sudomail-build >/dev/null 2>&1 || useradd --system --no-create-home sudomail-build
arches=(x86_64 aarch64)
for arch in "${arches[@]}"; do
  build="$work/build-$arch"
  mkdir "$build"
  "$here/pkgbuild.sh" "$version" "$packages" >"$build/PKGBUILD"
  cp "$packages/sudomail-$version-linux-$arch.tar.gz" "$build/"
  sed "s/^CARCH=.*/CARCH=\"$arch\"/" /etc/makepkg.conf >"$build/makepkg.conf"
  chown -R sudomail-build "$build"
  (cd "$build" && runuser -u sudomail-build -- makepkg --config "$build/makepkg.conf" \
    --nodeps --noconfirm >/dev/null)
  test -f "$build/sudomail-bin-$version-1-$arch.pkg.tar.zst"
done

# Signed with the release key only, from a GnuPG folder of its own.
export GNUPGHOME="$work/gnupg"
mkdir -m 700 "$GNUPGHOME"
printf '%s\n' "$SUDOMAIL_APT_SIGNING_KEY" | gpg --batch --quiet --import 2>/dev/null
key="$(gpg --batch --with-colons --list-secret-keys | awk -F: '/^fpr/ {print $10; exit}')"
if [ -z "$key" ]; then
  echo "SUDOMAIL_APT_SIGNING_KEY holds no secret key" >&2
  exit 1
fi
sign() { gpg --batch --yes --local-user "$key" --digest-algo SHA512 --detach-sign -o "$1.sig" "$1"; }

for arch in "${arches[@]}"; do
  pkg="sudomail-bin-$version-1-$arch.pkg.tar.zst"
  repo="$work/repo-$arch"
  mkdir "$repo"
  cp "$work/build-$arch/$pkg" "$repo/"
  sign "$repo/$pkg"
  # The database names the package and carries its signature.
  repo-add --quiet "$repo/sudomail.db.tar.gz" "$repo/$pkg"
  sign "$repo/sudomail.db.tar.gz"
  cp "$repo/sudomail.db.tar.gz" "$out/arch-$arch-sudomail.db"
  cp "$repo/sudomail.db.tar.gz.sig" "$out/arch-$arch-sudomail.db.sig"
  cp "$repo/$pkg" "$repo/$pkg.sig" "$out/"
  chmod 644 "$out/arch-$arch-sudomail.db" "$out/arch-$arch-sudomail.db.sig" "$out/$pkg" "$out/$pkg.sig"
  ls "$out/arch-$arch-sudomail.db" "$out/arch-$arch-sudomail.db.sig" "$out/$pkg" "$out/$pkg.sig"
done
