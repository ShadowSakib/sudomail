#!/usr/bin/env bash
# Builds Sudomail for Linux and packs it three ways, in dist/:
#
#   sudomail-<version>-linux-<arch>.tar.gz   the binary, desktop file, metainfo and icons, with
#                                          install.sh (into ~/.local, no root) and uninstall.sh;
#                                          it updates itself (src/update_linux.rs)
#   sudomail_<version>_<debarch>.deb         the same, installed into /usr (Ubuntu 24.04)
#   sudomail-<version>-1.<arch>.rpm          the same, installed into /usr (Fedora, openSUSE)
#
# A release build carries the Google and Microsoft sign-in clients and the usage counts'
# key, as the Mac one does (scripts/bundle-macos.sh): from the environment (CI passes the
# repository secrets), or with SUDOMAIL_RELEASE=1 from ~/.config/sudomail/oauth.env. The .deb and
# the .rpm add Sudomail's package source when the distributor supplies its key files (see
# linux/), and the system updates them; the tarball's Sudomail updates itself.
#
# SUDOMAIL_BINARY=<path> packs that binary and skips the build. CARGO_TARGET_DIR is honoured.
# Needs dpkg-deb for the .deb and rpmbuild for the .rpm (each is skipped without its tool).
set -euo pipefail
cd "$(dirname "$0")/.."

APP_ID=com.sudomail.app
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
ARCH="$(uname -m)"
DIST=dist

# Build-time settings for official builds (the usage-count key), kept outside the repo.
# Without the file the build sends no usage counts.
BUILD_ENV="${HOME}/.config/sudomail/build.env"
if [ -f "$BUILD_ENV" ]; then
  set -a
  # shellcheck disable=SC1090
  . "$BUILD_ENV"
  set +a
fi

# The sign-in clients, read from oauth.env line by line and never run as a script, unless
# the environment already has them (as in CI).
OAUTH_ENV="${HOME}/.config/sudomail/oauth.env"
if [ "${SUDOMAIL_RELEASE:-}" = "1" ] && [ -z "${SUDOMAIL_BUILTIN_GOOGLE_CLIENT_ID:-}" ] && [ -f "$OAUTH_ENV" ]; then
  oauth_value() {
    sed -n "s/^[[:space:]]*$1[[:space:]]*=[[:space:]]*//p" "$OAUTH_ENV" | head -1 | tr -d '"'
  }
  export SUDOMAIL_BUILTIN_GOOGLE_CLIENT_ID="$(oauth_value SUDOMAIL_GOOGLE_CLIENT_ID)"
  export SUDOMAIL_BUILTIN_GOOGLE_CLIENT_SECRET="$(oauth_value SUDOMAIL_GOOGLE_CLIENT_SECRET)"
  export SUDOMAIL_BUILTIN_MICROSOFT_CLIENT_ID="$(oauth_value SUDOMAIL_MICROSOFT_CLIENT_ID)"
fi
if [ "${SUDOMAIL_RELEASE:-}" = "1" ]; then
  for name in SUDOMAIL_BUILTIN_GOOGLE_CLIENT_ID SUDOMAIL_BUILTIN_GOOGLE_CLIENT_SECRET SUDOMAIL_BUILTIN_MICROSOFT_CLIENT_ID; do
    [ -n "${!name:-}" ] || { echo "error: $name is empty: set it or check $OAUTH_ENV" >&2; exit 1; }
  done
  echo "Including the Google and Microsoft sign-in clients"
  # Release builds look for new versions in the website's manifest; the system installs
  # them from the APT or DNF repository (src/update_linux.rs). Others never.
  export SUDOMAIL_UPDATE_FEED="${SUDOMAIL_UPDATE_FEED:-https://sudomail.app/releases/latest.json}"
fi

if [ -n "${SUDOMAIL_BINARY:-}" ]; then
  BINARY="$SUDOMAIL_BINARY"
  echo "Packing $BINARY (no build)"
else
  scripts/gpui-patch.sh sync
  cargo build --release
  BINARY="${CARGO_TARGET_DIR:-target}/release/sudomail"
fi
[ -x "$BINARY" ] || { echo "error: no binary at $BINARY" >&2; exit 1; }

scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT
mkdir -p "$DIST"

# Lays out <root>/<prefix>: bin/sudomail and the share/ files, as they install.
lay_out() {
  local root=$1
  install -Dm755 "$BINARY" "$root/bin/sudomail"
  # The assistants' helper (`src/bin/sudomail-mcp.rs`), built beside the app.
  install -Dm755 "$(dirname "$BINARY")/sudomail-mcp" "$root/bin/sudomail-mcp"
  if command -v strip >/dev/null; then
    strip --strip-unneeded "$root/bin/sudomail" "$root/bin/sudomail-mcp"
  fi
  install -Dm644 "linux/$APP_ID.desktop" "$root/share/applications/$APP_ID.desktop"
  install -Dm644 "linux/$APP_ID.metainfo.xml" "$root/share/metainfo/$APP_ID.metainfo.xml"
  local icon size
  for icon in linux/icons/*/"$APP_ID.png"; do
    size="$(basename "$(dirname "$icon")")"
    install -Dm644 "$icon" "$root/share/icons/hicolor/$size/apps/$APP_ID.png"
  done
}

# The tarball.
name="sudomail-$VERSION-linux-$ARCH"
tree="$scratch/$name"
lay_out "$tree"
install -m644 LICENSE "$tree/LICENSE"

cat >"$tree/install.sh" <<'EOF'
#!/usr/bin/env bash
# Installs Sudomail for this user only, into ~/.local (or PREFIX), with no root. It updates
# itself there.
# Sudomail needs WebKitGTK 4.1 and GTK 3, which most desktops have; on Ubuntu or Debian:
#   sudo apt install libwebkit2gtk-4.1-0 libgtk-3-0 libxkbcommon-x11-0 libvulkan1
set -euo pipefail
cd "$(dirname "$0")"
PREFIX="${PREFIX:-$HOME/.local}"
APP_ID=com.sudomail.app

install -Dm755 bin/sudomail "$PREFIX/bin/sudomail"
install -Dm755 bin/sudomail-mcp "$PREFIX/bin/sudomail-mcp"
# The launcher runs the binary by its full path: ~/.local/bin is not always on the PATH
# the desktop starts apps with.
mkdir -p "$PREFIX/share/applications"
sed "s|^Exec=sudomail |Exec=$PREFIX/bin/sudomail |" "share/applications/$APP_ID.desktop" \
  >"$PREFIX/share/applications/$APP_ID.desktop"
chmod 644 "$PREFIX/share/applications/$APP_ID.desktop"
install -Dm644 "share/metainfo/$APP_ID.metainfo.xml" "$PREFIX/share/metainfo/$APP_ID.metainfo.xml"
for icon in share/icons/hicolor/*/apps/"$APP_ID.png"; do
  install -Dm644 "$icon" "$PREFIX/$icon"
done

if command -v update-desktop-database >/dev/null; then
  update-desktop-database -q "$PREFIX/share/applications" || true
fi
if command -v gtk-update-icon-cache >/dev/null; then
  gtk-update-icon-cache -q -t "$PREFIX/share/icons/hicolor" || true
fi
echo "Sudomail is installed in $PREFIX. Uninstall with ./uninstall.sh"
EOF

cat >"$tree/uninstall.sh" <<'EOF'
#!/usr/bin/env bash
# Takes away what install.sh put in ~/.local (or PREFIX). Mail and settings stay, in
# ~/.local/share/sudomail.
set -euo pipefail
PREFIX="${PREFIX:-$HOME/.local}"
APP_ID=com.sudomail.app

rm -f "$PREFIX/bin/sudomail" "$PREFIX/bin/sudomail-mcp" \
  "$PREFIX/share/applications/$APP_ID.desktop" \
  "$PREFIX/share/metainfo/$APP_ID.metainfo.xml" \
  "$PREFIX"/share/icons/hicolor/*/apps/"$APP_ID.png"

if command -v update-desktop-database >/dev/null; then
  update-desktop-database -q "$PREFIX/share/applications" || true
fi
if command -v gtk-update-icon-cache >/dev/null && [ -d "$PREFIX/share/icons/hicolor" ]; then
  gtk-update-icon-cache -q -t "$PREFIX/share/icons/hicolor" || true
fi
echo "Sudomail is uninstalled from $PREFIX"
EOF
chmod 755 "$tree/install.sh" "$tree/uninstall.sh"

tarball="$DIST/$name.tar.gz"
tar -C "$scratch" --owner=0 --group=0 --numeric-owner -czf "$tarball" "$name"
echo "$tarball"

# The .deb.
pack_deb() {
debarch="$(dpkg --print-architecture)"
root="$scratch/deb"
lay_out "$root/usr"
install -Dm644 LICENSE "$root/usr/share/doc/sudomail/copyright"
mkdir -p "$root/etc" "$root/DEBIAN"
# Sudomail's package source (sudomail.app/apt, served from the GitHub releases by the website) and
# the key its index is signed with, so the system's updates bring new versions. The source
# is a conffile: one the person edits or removes stays as they left it. A build carries a
# repository only when the distributor supplies the key (linux/sudomail-archive-keyring.gpg);
# without one, the package installs the app and leaves the system's sources alone.
if [ -f linux/sudomail-archive-keyring.gpg ]; then
install -Dm644 linux/sudomail-archive-keyring.gpg "$root/usr/share/keyrings/sudomail-archive-keyring.gpg"
mkdir -p "$root/etc/apt/sources.list.d"
cat >"$root/etc/apt/sources.list.d/sudomail.sources" <<EOF
Types: deb
URIs: https://sudomail.app/apt
Suites: stable
Components: main
Architectures: $debarch
Signed-By: /usr/share/keyrings/sudomail-archive-keyring.gpg
EOF
chmod 644 "$root/etc/apt/sources.list.d/sudomail.sources"
echo /etc/apt/sources.list.d/sudomail.sources >"$root/DEBIAN/conffiles"
fi
# dpkg's triggers refresh the desktop database and the icon cache: no maintainer scripts.
# The t64 names are Ubuntu 24.04's; each also provides the older name.
cat >"$root/DEBIAN/control" <<EOF
Package: sudomail
Version: $VERSION
Architecture: $debarch
Maintainer: Sudomail <hello@sudomail.app>
Installed-Size: $(du -sk "$root/usr" "$root/etc" | awk '{s+=$1} END {print s}')
Depends: libc6 (>= 2.39), libwebkit2gtk-4.1-0, libgtk-3-0t64 | libgtk-3-0, libxkbcommon0, libxkbcommon-x11-0, libxcb1, libvulkan1, libssl3t64 | libssl3, libfontconfig1, libfreetype6
Recommends: mesa-vulkan-drivers, packagekit
Section: mail
Priority: optional
Homepage: https://sudomail.app
Description: A calm, fast email client
 A native email client written in Rust and drawn on the GPU. Every action is
 one key, your mail stays on your computer, and there is nothing in it you did
 not ask for. Gmail, Microsoft and any IMAP account, split inbox, snooze and
 reminders.
EOF
deb="$DIST/sudomail_${VERSION}_${debarch}.deb"
dpkg-deb --build --root-owner-group -Zxz "$root" "$deb" >/dev/null
echo "$deb"
}

# The .rpm: the same files in /usr, and Sudomail's package source (sudomail.app/rpm, served from
# the GitHub releases by the website, its packages signed with the APT repository's key), so
# dnf, zypper and GNOME Software bring new versions. dnf takes the key from the source's
# gpgkey= the first time it updates from it: rpm cannot import a key while installing a
# package (its database is locked). openSUSE reads its sources from /etc/zypp/repos.d, so
# the package writes that one when zypper is there and leaves Fedora's alone. rpmbuild reads
# the libraries the binary links from the binary itself (libwebkit2gtk-4.1.so.0()(64bit) and
# so on), so the one package installs on Fedora and openSUSE alike, whatever each names its
# packages. Vulkan and fontconfig are opened at run time, so they are named here.
# metadata_expire=1h: dnf reads the source's lists again after an hour, not its default 48
# hours, so a new version is seen soon after its release (the lists are a few kilobytes).
pack_rpm() {
local top="$scratch/rpmbuild" tree="$scratch/rpm" repo_files=""
lay_out "$tree/usr"
install -Dm644 LICENSE "$tree/usr/share/licenses/sudomail/LICENSE"
mkdir -p "$top"
# As with the .deb: a repository only when the distributor's key is here.
if [ -f linux/sudomail-archive-key.asc ]; then
install -Dm644 linux/sudomail-archive-key.asc "$tree/usr/share/sudomail/sudomail.asc"
mkdir -p "$tree/etc/yum.repos.d"
cat >"$tree/etc/yum.repos.d/sudomail.repo" <<'EOF'
[sudomail]
name=Sudomail
baseurl=https://sudomail.app/rpm/$basearch
enabled=1
gpgcheck=1
repo_gpgcheck=1
gpgkey=file:///usr/share/sudomail/sudomail.asc
metadata_expire=1h
EOF
chmod 644 "$tree/etc/yum.repos.d/sudomail.repo"
repo_files='%config(noreplace) /etc/yum.repos.d/sudomail.repo
/usr/share/sudomail/sudomail.asc'
fi
cat >"$top/sudomail.spec" <<EOF
Name: sudomail
Version: $VERSION
Release: 1
Summary: A calm, fast email client
License: MIT
URL: https://sudomail.app
Requires: libvulkan.so.1()(64bit)
Requires: libfontconfig.so.1()(64bit)
# Packed from a binary already built and stripped: no debug package, no build-id links,
# and none of the distribution's post-install steps.
%global debug_package %{nil}
%global _build_id_links none
%global __spec_install_post %{nil}

%description
A native email client written in Rust and drawn on the GPU. Every action is one key, your
mail stays on your computer, and there is nothing in it you did not ask for. Gmail,
Microsoft and any IMAP account, split inbox, snooze and reminders.

%install
cp -a "$tree/." "%{buildroot}/"

# openSUSE: the same source for zypper, unless one is there already (left as the person
# left it). Taken away with the package.
%post
if [ -f /etc/yum.repos.d/sudomail.repo ] && [ -d /etc/zypp/repos.d ] && [ ! -e /etc/zypp/repos.d/sudomail.repo ]; then
  sed 's/^enabled=1\$/enabled=1\ntype=rpm-md\nautorefresh=1/' /etc/yum.repos.d/sudomail.repo \
    >/etc/zypp/repos.d/sudomail.repo || :
fi

%postun
if [ "\$1" = 0 ]; then
  rm -f /etc/zypp/repos.d/sudomail.repo
fi

%files
%license /usr/share/licenses/sudomail/LICENSE
$repo_files
/usr/bin/sudomail
/usr/bin/sudomail-mcp
/usr/share/applications/$APP_ID.desktop
/usr/share/metainfo/$APP_ID.metainfo.xml
/usr/share/icons/hicolor/*/apps/$APP_ID.png
EOF
rpmbuild -bb --quiet --target "$ARCH" --define "_topdir $top" "$top/sudomail.spec" >/dev/null
local rpm="$DIST/sudomail-$VERSION-1.$ARCH.rpm"
mv "$top/RPMS/$ARCH/sudomail-$VERSION-1.$ARCH.rpm" "$rpm"
echo "$rpm"
}

if command -v dpkg-deb >/dev/null; then
  pack_deb
else
  echo "dpkg-deb not found: no .deb" >&2
fi
if command -v rpmbuild >/dev/null; then
  pack_rpm
else
  echo "rpmbuild not found: no .rpm" >&2
fi
