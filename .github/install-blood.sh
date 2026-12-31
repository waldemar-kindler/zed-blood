#!/bin/bash
# ABOUTME: Downloads Blood for the tests and checks it: install-blood.sh DIRECTORY pinned|latest
# ABOUTME: The checksum of the pinned version is below; for the latest it is the one its release states.
set -euo pipefail
directory=$1 release=$2
releases=https://github.com/anomalyco/blood/releases
version=0.0.28
sha256=67037f4b13d6e8eacfd9f320dac2a02f9f6fe393263bed06d02ba281db2d9ee1

if [ "$release" = latest ]; then
    url=$(curl -sSfL -o /dev/null -w '%{url_effective}' "$releases/latest")
    version=${url##*/v}
    sha256=
fi
if ! [[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
    echo "not a version: $version" >&2
    exit 1
fi
archive=blood-$version-macos-arm64.tar.gz
mkdir -p "$directory"
cd "$directory"
curl -sSfLO --retry 3 "$releases/download/v$version/$archive"
if [ -z "$sha256" ]; then
    sha256=$(curl -sSfL --retry 3 "$releases/download/v$version/SHA256SUMS.txt" | awk -v name="$archive" '$2 == name { print $1 }')
fi
echo "$sha256  $archive" | shasum -a 256 -c -
tar xzf "$archive"
rm "$archive"
./blood --version
