#!/bin/sh
set -eu

here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
root=$(CDPATH= cd -- "$here/../.." && pwd)
out=$(pwd)
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/Cargo.toml" | head -n 1)
[ -n "$version" ] || {
    echo "无法从 Cargo.toml 读取版本号" >&2
    exit 1
}

work=$(mktemp -d "${TMPDIR:-/tmp}/mchose-pkg.XXXXXX")
trap 'rm -rf "$work"' EXIT

src="$work/mchose-$version"
mkdir -p "$src"
tar -C "$root" \
    --exclude='./target' \
    --exclude='./.git' \
    --exclude='./gui/build' \
    --exclude='./gui/.venv' \
    --exclude='./gui/__pycache__' \
    --exclude='*.pyc' \
    -cf - . | tar -C "$src" -xf -
tar -C "$work" -czf "$work/mchose-$version.tar.gz" "mchose-$version"

sed "s/^pkgver=.*/pkgver=$version/" "$here/PKGBUILD" > "$work/PKGBUILD"
cp "$here/mchose.install" "$work/"

cd "$work"
makepkg -f

pkg=$(find "$work" -maxdepth 1 -name "mchose-$version-*.pkg.tar.zst" -print -quit)
[ -n "$pkg" ] || {
    echo "makepkg 没有生成 .pkg.tar.zst" >&2
    exit 1
}

cp "$pkg" "$out/"
printf '%s\n' "$out/$(basename "$pkg")"
