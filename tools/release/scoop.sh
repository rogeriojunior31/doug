#!/usr/bin/env bash
# The Scoop manifest of a release, on stdout: bucket/doug.json. Run after each release by
# .github/workflows/package-managers.yml with the Windows zip's checksum from the release.
#   bash tools/release/scoop.sh VERSION SHA256 > bucket/doug.json
# Scoop's own `checkver`/`autoupdate` read the same places, so `scoop update doug` finds a release
# even before this file is written for it.
set -euo pipefail
[ $# = 2 ] || { echo "usage: scoop.sh VERSION SHA256" >&2; exit 1; }
version=${1#v} sha=$2
[[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "scoop.sh: '$version' is not a version" >&2; exit 1; }
[[ $sha =~ ^[0-9a-f]{64}$ ]] || { echo "scoop.sh: '$sha' is not a sha256" >&2; exit 1; }
repo=https://github.com/rogeriojunior31/doug
cat <<JSON
{
    "version": "$version",
    "description": "Pixel-art characters and animations from text files",
    "homepage": "$repo",
    "license": "MIT",
    "architecture": {
        "64bit": {
            "url": "$repo/releases/download/v$version/doug-x86_64-pc-windows-msvc.zip",
            "hash": "$sha"
        }
    },
    "bin": "doug.exe",
    "checkver": "github",
    "autoupdate": {
        "architecture": {
            "64bit": {
                "url": "$repo/releases/download/v\$version/doug-x86_64-pc-windows-msvc.zip",
                "hash": {
                    "url": "\$url.sha256"
                }
            }
        }
    }
}
JSON
