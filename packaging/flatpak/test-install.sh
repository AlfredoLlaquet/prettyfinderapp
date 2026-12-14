#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
# Run in a clean test account with Flathub configured, a session bus and an X11 display.
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
bundle=$(realpath "${1:?Pass the downloaded Pretty Finder .flatpak file.}")
evidence=$(realpath -m "${2:?Pass a folder to keep the test reports and rendered PDF pages.}")
id=org.thecrumbs.PrettyFinder
version=$(awk -F '"' '/^version = /{print $2; exit}' "$root/bridge/Cargo.toml")
[[ $(basename "$bundle") == "PrettyFinder-$version-Linux-x86_64.flatpak" ]]
if flatpak --user info "$id" >/dev/null 2>&1; then
    echo "Use a clean account. This test installs and removes Pretty Finder." >&2
    exit 1
fi

work=$(mktemp -d "$HOME/prettyfinder-flatpak-test.XXXXXX")
remote="prettyfinder-test-$$"
cleanup() {
    flatpak --user remote-delete "$remote" 2>/dev/null || true
    rm -rf "$work"
}
trap cleanup EXIT
mkdir -p "$evidence"
checks="$root/tests/installer/runtime-check.py"
documents=(--documents "$work/Cartas y café" --inventory "$work/before.json")
python3 "$checks" prepare "${documents[@]}"

# Host Python drives the copies inside the sandbox. Invoking a binary directly
# from the installed tree could accidentally use the host's Poppler or libraries.
for command in prettyfinder-worker pdftoppm; do
    printf '#!/bin/sh\nexec flatpak run --user --command=%s %s "$@"\n' "$command" "$id" > "$work/$command"
    chmod +x "$work/$command"
done

check_installation() {
    local installed component
    installed=$(flatpak --user info --show-location "$id")
    for component in prettyfinder prettyfinder-worker pdftotext pdftoppm pdfinfo; do
        test -x "$installed/files/bin/$component"
    done
    test ! -e "$installed/files/bin/acwrd2tx"
    test ! -e "$installed/files/bin/antiword"
    cmp "$root/bridge/acwrd2tx/LICENSE" "$installed/files/share/doc/prettyfinder/LICENSES/AcWrd2Tx.txt"
    grep -F '| acwrd2tx |' "$installed/files/share/doc/prettyfinder/LICENSES/rust/DEPENDENCIES.md"
    test -s "$installed/files/share/doc/prettyfinder/LICENSES/native/poppler/COPYING"
    test -s "$installed/files/share/doc/prettyfinder/LICENSES/native/poppler-data/COPYING"
    test -s "$installed/files/share/metainfo/$id.metainfo.xml"
    test -s "$installed/files/share/icons/hicolor/128x128/apps/$id.png"
    test -s "$installed/files/share/icons/hicolor/512x512/apps/$id.png"
    test ! -e "$installed/files/share/icons/hicolor/1024x1024/apps/$id.png"
    grep -Fx "Icon=$id" "$installed/files/share/applications/$id.desktop"
    flatpak run --user --env=QT_QPA_PLATFORM=xcb "$id" --version | grep -Fx "prettyfinder $version"
    flatpak run --user --env=QT_QPA_PLATFORM=xcb "$id" --smoke-test
    "$work/prettyfinder-worker" --version | grep -Fx "prettyfinder-worker $version"
    python3 "$checks" verify "${documents[@]}" --worker "$work/prettyfinder-worker" \
        --pdf-renderer "$work/pdftoppm" --evidence "$evidence/$1.json"
}

flatpak --user install --noninteractive --bundle "$bundle"
check_installation fresh
flatpak --user uninstall --noninteractive "$id"

# The first release has no predecessor. Make a marked local build with an
# earlier date, then install the real download over it and verify its commit.
repo="$work/repo"
ostree --repo="$repo" init --mode=archive-z2
flatpak build-import-bundle "$repo" "$bundle"
ref="app/$id/x86_64/stable"
current=$(ostree --repo="$repo" rev-parse "$ref")
ostree --repo="$repo" checkout --user-mode "$current" "$work/earlier"
ostree --repo="$repo" refs --delete "$ref"
touch "$work/earlier/files/earlier-build"
flatpak build-export --timestamp=2000-01-01T00:00:00Z "$repo" "$work/earlier" stable
flatpak --user remote-add --no-gpg-verify "$remote" "file://$repo"
flatpak --user install --noninteractive "$remote" "$id//stable"
test -f "$(flatpak --user info --show-location "$id")/files/earlier-build"
flatpak --user install --noninteractive --bundle "$bundle"
test "$(flatpak --user info --show-commit "$id")" = "$current"
test ! -e "$(flatpak --user info --show-location "$id")/files/earlier-build"
check_installation updated
flatpak --user uninstall --noninteractive "$id"
if flatpak --user info "$id" >/dev/null 2>&1; then
    echo "Flatpak still lists Pretty Finder after removal." >&2
    exit 1
fi
python3 "$checks" unchanged "${documents[@]}"
echo "The Flatpak passed installation, search, preview, update and removal. All original documents are unchanged."
