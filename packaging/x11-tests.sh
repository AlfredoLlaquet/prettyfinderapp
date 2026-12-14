#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# A private X server, desktop session bus and window manager for the native XCB tests.
set -eu
runtime=$(mktemp -d)
export XDG_RUNTIME_DIR="$runtime"
Xvfb -screen 0 1920x1500x24 -displayfd 3 -nolisten tcp 3>"$runtime/display" &
server=$!
trap 'kill "$server" 2>/dev/null || :; rm -rf "$runtime"' EXIT
attempts=0
while [ ! -s "$runtime/display" ]; do
    kill -0 "$server"
    attempts=$((attempts + 1))
    [ "$attempts" -le 30 ] || exit 1
    sleep 1
done
export DISPLAY=":$(cat "$runtime/display")" QT_QPA_PLATFORM=xcb
dbus-run-session -- sh -ec '
    # Openbox signals when it has taken control of the display. Without
    # this step, reparenting can hide the first test window during startup.
    openbox --startup "touch \"$XDG_RUNTIME_DIR/desktop-ready\"" >"$XDG_RUNTIME_DIR/window-manager.log" 2>&1 &
    wm=$!
    trap "kill $wm 2>/dev/null || :" EXIT
    attempts=0
    while [ ! -f "$XDG_RUNTIME_DIR/desktop-ready" ]; do
        attempts=$((attempts + 1))
        if ! kill -0 "$wm" 2>/dev/null || [ "$attempts" -gt 30 ]; then
            cat "$XDG_RUNTIME_DIR/window-manager.log" >&2
            exit 1
        fi
        sleep 1
    done
    "$@"
' sh "$@"
