#!/usr/bin/env bash
# Linux .deb を作る。使い方: build-deb.sh <pl2pl バイナリ> <版> <amd64|arm64> <出力ディレクトリ>
set -euo pipefail
bin="$1"; ver="$2"; arch="$3"; out="$4"
root="$(cd "$(dirname "$0")/.." && pwd)"
pkg="$(mktemp -d)/pl2pl_${ver}_${arch}"
mkdir -p "$pkg/DEBIAN" "$pkg/usr/bin" "$pkg/usr/share/doc/pl2pl" "$pkg/usr/share/applications"
install -m 0755 "$bin" "$pkg/usr/bin/pl2pl"
# 取り込んだ変換器(あれば)。pl2pl web は ../lib/pl2pl を探す。環境変数 CONVERTERS_DIR=components/bin
if [ -n "${CONVERTERS_DIR:-}" ] && ls "$CONVERTERS_DIR"/* >/dev/null 2>&1; then
  mkdir -p "$pkg/usr/lib/pl2pl"; install -m 0755 "$CONVERTERS_DIR"/* "$pkg/usr/lib/pl2pl/"
fi
install -m 0644 "$root/README.md" "$root/README.japan.md" "$root/LICENSE" "$pkg/usr/share/doc/pl2pl/"
cat > "$pkg/usr/share/applications/pl2pl.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=pl2pl
Comment=Java dialect auto-detection and conversion
Exec=pl2pl
Terminal=true
Categories=Development;
EOF
cat > "$pkg/DEBIAN/control" <<EOF
Package: pl2pl
Version: ${ver}
Section: devel
Priority: optional
Architecture: ${arch}
Depends: libc6, libwayland-client0
Recommends: xdg-desktop-portal
Maintainer: aon-co-jp <noreply@users.noreply.github.com>
Homepage: https://github.com/aon-co-jp/pl2pl
Description: Java dialect auto-detection and conversion to Rust/RPoem/Python stacks
 Detects the Java dialect, standard and source format and converts to
 FastAPI, RFastAPI, Rust+Poem or Rust+RPoem projects.
EOF
mkdir -p "$out"
dpkg-deb --root-owner-group --build "$pkg" "$out/pl2pl_${ver}_${arch}.deb" >/dev/null
echo "$out/pl2pl_${ver}_${arch}.deb"
