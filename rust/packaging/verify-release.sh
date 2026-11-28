#!/usr/bin/env bash
# A release is ready only when both matching architecture packages exist.
set -euo pipefail

assets=${1:?Release assets directory required}
manifest="$(dirname "$0")/../Cargo.toml"
version=$(awk -F '"' '$1 ~ /^version[[:space:]]*=/ {print $2; exit}' "$manifest")
case "$version" in
    ''|*[!0-9A-Za-z.-]*) echo 'Invalid Cargo package version' >&2; exit 1 ;;
esac

if [[ $# -ge 2 && "$2" != "v$version" ]]; then
    echo "Release tag must be v$version" >&2
    exit 1
fi

cd "$assets"
for arch in x86_64 aarch64; do
    archive="safehalt-next-$version-linux-$arch.tar.gz"
    [[ -f "$archive" && -f "$archive.sha256" ]] || {
        echo "Missing verified release assets for $arch" >&2
        exit 1
    }
    sha256sum -c "$archive.sha256"
done
