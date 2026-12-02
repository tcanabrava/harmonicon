#!/usr/bin/env python3
# SPDX-License-Identifier: MIT

"""Stage and sign a macOS app and its instrument launchers for a disk image."""

import argparse
import plistlib
import shutil
import subprocess
import tempfile
from pathlib import Path

PACKAGING = Path(__file__).resolve().parent
ASSETS = PACKAGING.parent.parent / "assets"


def make_icon(source, destination):
    with tempfile.TemporaryDirectory() as work:
        iconset = Path(work) / "Harmonicon.iconset"
        iconset.mkdir()
        for size in (16, 32, 128, 256, 512):
            for scale, suffix in ((1, ""), (2, "@2x")):
                pixels = str(size * scale)
                subprocess.run(
                    ["sips", "-z", pixels, pixels, str(source), "--out",
                     str(iconset / f"icon_{size}x{size}{suffix}.png")],
                    check=True, stdout=subprocess.DEVNULL,
                )
        subprocess.run(["iconutil", "-c", "icns", str(iconset), "-o", str(destination)], check=True)


def assemble(directory, binary, version):
    template = plistlib.loads((PACKAGING / "Info.plist").read_bytes())
    version = version.removeprefix("v").split("-", 1)[0].split("+", 1)[0]
    directory.mkdir(parents=True)
    icons = sorted((ASSETS / "images/instruments").glob("*.png"))
    editions = [(None, ASSETS / "icons/icon.png"), *((icon.stem, icon) for icon in icons)]
    for edition, source in editions:
        name = f"Harmonicon for {edition.capitalize()}" if edition else "Harmonicon"
        bundle = directory / f"{name}.app"
        contents = bundle / "Contents"
        executables = contents / "MacOS"
        resources = contents / "Resources"
        executables.mkdir(parents=True)
        resources.mkdir()

        info = dict(template, CFBundleName=name, CFBundleDisplayName=name,
                    CFBundleShortVersionString=version, CFBundleVersion=version,
                    CFBundleIconFile="Harmonicon.icns")
        launcher = PACKAGING / "harmonicon-launcher.sh"
        if edition:
            info["CFBundleIdentifier"] += f".{edition}"
            info["HarmoniconInstrument"] = edition
            launcher = PACKAGING / "instrument-launcher.sh"
        else:
            shutil.copy2(binary, executables / "harmonicon-bin")
            shutil.copytree(ASSETS, executables / "assets")

        executable = executables / info["CFBundleExecutable"]
        shutil.copyfile(launcher, executable)
        executable.chmod(0o755)
        (contents / "Info.plist").write_bytes(plistlib.dumps(info))
        make_icon(source, resources / info["CFBundleIconFile"])

        subprocess.run(["codesign", "--force", "--deep", "--sign", "-", str(bundle)], check=True)
        subprocess.run(["codesign", "--verify", "--deep", "--strict", str(bundle)], check=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("version")
    parser.add_argument("stage", type=Path)
    args = parser.parse_args()
    assemble(args.stage / "Harmonicon", args.binary, args.version)
