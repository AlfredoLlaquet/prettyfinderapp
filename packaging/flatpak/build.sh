#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
# Run from a clean Git checkout. The optional second argument is the archive
# that the Linux tests and the KDE build share on GitHub Actions.
set -euo pipefail

root=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
revision=$(git -C "$root" rev-parse HEAD)
mkdir -p "${1:?Pass an output folder for the Linux bundle and its matching sources.}"
output=$(realpath "$1")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if [[ $# == 1 ]]; then
    archive="$work/prettyfinder-source.tar.gz"
    python3 "$root/tools/source_bundle.py" --output "$archive"
else
    archive=$(realpath "$2")
fi

cd "$work"
id=org.thecrumbs.PrettyFinder
mkdir source
tar -xzf "$archive" --strip-components=1 -C source
if [[ $(cat source/SOURCE-REVISION.txt) != "$revision" ]]; then
    echo "The source archive and the checked-out Git commit do not match." >&2
    exit 1
fi
version=$(awk -F '"' '/^version = /{print $2; exit}' source/bridge/Cargo.toml)
[[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]
recipe=source/packaging/flatpak
cp "$recipe/$id.json" .
sed -e "s/@VERSION@/$version/g" -e "s/@DATE@/$(git -C "$root" log -1 --format=%cs)/g" \
    "$recipe/$id.metainfo.xml.in" > "$recipe/$id.metainfo.xml"

# The Flathub build image runs as root and has a system-wide copy of the
# KDE tools. Local developers use their own account's Flathub installation.
scope=--user
if (( EUID == 0 )); then scope=--system; fi
flatpak-builder "$scope" --assumeyes --install-deps-from=flathub --arch=x86_64 \
    --sandbox --disable-rofiles-fuse --bundle-sources --repo=repo build "$id.json"
bundle="PrettyFinder-$version-Linux-x86_64.flatpak"
flatpak build-bundle --arch=x86_64 --runtime-repo=https://dl.flathub.org/repo/flathub.flatpakrepo \
    repo "$bundle" "$id" stable

# Copy what Flatpak Builder actually used, including the Poppler archives
# and the Rust sources. Confirm that the download will support offline builds.
ostree --repo=repo checkout --user-mode --subpath=files "runtime/$id.Sources/x86_64/stable" sources
cmp source/SOURCE-REVISION.txt sources/manifest/source/SOURCE-REVISION.txt
cmp source/bridge/Cargo.lock sources/manifest/source/bridge/Cargo.lock
test -s sources/manifest/source/.cargo/config.toml
test -s sources/manifest/source/bridge/acwrd2tx/src/lib.rs
test -d sources/manifest/source/vendor
for source in sources/downloads/*/poppler-data-*.tar.gz sources/downloads/*/poppler-*.tar.xz; do
    expected=$(basename "$(dirname "$source")")
    printf '%s  %s\n' "$expected" "$source" | sha256sum --check
done
(
    cd sources
    find manifest downloads -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > SHA256SUMS
)
source_name="PrettyFinder-$version-Linux-Flatpak-Sources.tar.xz"
tar -cJf "$source_name" sources
sha256sum "$bundle" "$source_name"
mv "$bundle" "$source_name" "$output/"
