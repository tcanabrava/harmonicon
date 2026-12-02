#!/bin/sh
# SPDX-License-Identifier: MIT
set -eu

here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
prefix=${1:-/usr/local}
share="${DESTDIR:-}${prefix}/share"
app_id=io.github.tcanabrava.harmonicon

for entry in "$here/$app_id".*.desktop; do
    filename=${entry##*/}
    icon=${filename%.desktop}
    instrument=${icon#"$app_id".}
    install -Dm644 "$entry" "$share/applications/$filename"
    install -Dm644 "$here/../../assets/images/instruments/$instrument.png" \
        "$share/icons/hicolor/256x256/apps/$icon.png"
done
