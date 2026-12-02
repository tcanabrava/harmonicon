#!/bin/sh
# SPDX-License-Identifier: MIT
set -eu

executables=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
instrument=$(/usr/libexec/PlistBuddy -c 'Print :HarmoniconInstrument' "$executables/../Info.plist")
collection=$(CDPATH= cd -- "$executables/../../.." && pwd)

for directory in "$collection" "$HOME/Applications/Harmonicon" /Applications/Harmonicon \
    "$HOME/Applications" /Applications; do
    launcher="$directory/Harmonicon.app/Contents/MacOS/harmonicon"
    if [ -x "$launcher" ]; then
        exec "$launcher" --instrument "$instrument" "$@"
    fi
done

/usr/bin/osascript -e 'display alert "Harmonicon is missing" message "Install the Harmonicon folder from the disk image, or put this launcher next to Harmonicon.app." as critical'
exit 1
