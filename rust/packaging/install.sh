#!/bin/sh
# Install the supplied prebuilt SafeHalt Next binary as a regular user.
set -eu

fail() {
    printf 'SafeHalt installation: %s\n' "$1" >&2
    exit 1
}

destination=${HOME:?HOME is not set}/.local/bin
replace=false
while [ "$#" -gt 0 ]; do
    case "$1" in
        --dest)
            [ "$#" -ge 2 ] || fail '--dest requires a directory'
            destination=$2
            shift 2
            ;;
        --replace)
            replace=true
            shift
            ;;
        --help)
            printf '%s\n' 'Usage: sh install.sh [--dest DIRECTORY] [--replace]'
            exit 0
            ;;
        *) fail "Unknown option: $1" ;;
    esac
done

[ -n "$destination" ] || fail 'Installation directory must not be empty'
[ "$(uname -s)" = Linux ] || fail 'This package is for Linux'
[ "$(id -u)" -ne 0 ] || fail 'Run the installer as a regular user, without sudo'

package_dir=$(CDPATH= cd "$(dirname "$0")" && pwd -P)
for required in safehalt-next TARGET_ARCH SHA256SUMS; do
    [ -f "$package_dir/$required" ] || fail "Package is missing $required"
done

package_arch=$(cat "$package_dir/TARGET_ARCH")
case "$package_arch" in
    x86_64|aarch64) ;;
    *) fail 'Unsupported package architecture' ;;
esac
[ "$(uname -m)" = "$package_arch" ] || fail "This package requires $package_arch"

# Check the contents before writing anything outside the package directory.
(cd "$package_dir" && sha256sum -c SHA256SUMS) || fail 'Package checksum verification failed'

mkdir -p -- "$destination"
installed=$destination/safehalt-next
if [ -L "$installed" ] || { [ -e "$installed" ] && [ ! -f "$installed" ]; }; then
    fail 'The destination is not a regular file'
fi
if [ -f "$installed" ]; then
    if cmp -s -- "$package_dir/safehalt-next" "$installed" && [ -x "$installed" ]; then
        printf 'SafeHalt Next is already installed at %s\n' "$installed"
        exit 0
    fi
    [ "$replace" = true ] || fail 'A different binary exists. Use --replace to update it explicitly.'
fi

install -m 0755 -- "$package_dir/safehalt-next" "$installed"
printf 'Installed SafeHalt Next at %s\n' "$installed"
"$installed" --version
