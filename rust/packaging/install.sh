#!/bin/sh
# Verify the package before launching its terminal wizard or installation backend.
set -eu

fail() { printf 'SafeHalt installation: %s\n' "$1" >&2; exit 1; }

mode=personal
destination=''
replace=false
unattended=false
consent=false
plan=false
while [ "$#" -gt 0 ]; do
    case "$1" in
        --mode) [ "$#" -ge 2 ] || fail '--mode requires a value'; mode=$2; shift 2 ;;
        --dest) [ "$#" -ge 2 ] || fail '--dest requires a directory'; destination=$2; shift 2 ;;
        --replace) replace=true; shift ;;
        --non-interactive) unattended=true; shift ;;
        --accept-terms) consent=true; shift ;;
        --plan) plan=true; shift ;;
        --help)
            printf '%s\n' 'Usage: sh install.sh [--mode personal|system|portable] [--dest DIRECTORY]' \
                'Unattended: --non-interactive --accept-terms [--replace]' \
                'Preview paths without installing: --plan'
            exit 0 ;;
        *) fail "Unknown option: $1" ;;
    esac
done

case "$mode" in personal|system|portable) ;; *) fail 'Invalid installation mode' ;; esac
[ -z "$destination" ] || [ "$mode" = personal ] || fail '--dest is only available for personal installations'
[ "$(uname -s)" = Linux ] || fail 'This package requires Linux'
uid=$(id -u)
package_dir=$(CDPATH= cd "$(dirname "$0")" && pwd -P)
for file in safehalt-next install.sh TARGET_ARCH BUILD_INFO LICENSE README.md safehalt.conf SHA256SUMS; do
    [ -f "$package_dir/$file" ] || fail "Package is missing $file"
done
package_arch=$(cat "$package_dir/TARGET_ARCH")
case "$package_arch" in x86_64|aarch64) ;; *) fail 'Unsupported package architecture' ;; esac
[ "$(uname -m)" = "$package_arch" ] || fail "This package requires $package_arch"
if ! verification=$(cd "$package_dir" && sha256sum -c SHA256SUMS 2>&1); then
    printf '%s\n' "$verification" >&2
    fail 'Package checksum verification failed'
fi

# The interactive wizard lives in the verified prebuilt binary. A child backend
# invocation is explicit and non-interactive; it never requests elevation.
if [ "$plan" = false ] && [ "$unattended" = false ]; then
    [ -t 0 ] && [ -t 1 ] || fail 'Open a terminal or use --non-interactive --accept-terms'
    [ "${TERM:-dumb}" != dumb ] || fail 'A full-screen terminal is required; unattended mode is available'
    if [ "$uid" -eq 0 ] && [ "$mode" != system ]; then
        fail 'Administrator installation requires the explicit --mode system option'
    fi
    set -- install-ui --mode "$mode"
    if [ -n "$destination" ]; then set -- "$@" --dest "$destination"; fi
    if [ "$replace" = true ]; then set -- "$@" --replace; fi
    exec "$package_dir/safehalt-next" "$@"
fi

if [ "$plan" = false ]; then
    [ "$consent" = true ] || fail 'Unattended installation requires --accept-terms'
fi

xdg_base() {
    case "$1" in /*) printf '%s\n' "$1" ;; *) printf '%s\n' "$2" ;; esac
}

case "$mode" in
    personal)
        [ "$uid" -ne 0 ] || fail 'Personal installation must use a regular user account'
        user_home=${HOME:?HOME is not set}
        case "$user_home" in /*) ;; *) fail 'HOME must be an absolute path' ;; esac
        bin_dir=${destination:-$user_home/.local/bin}
        case "$bin_dir" in /*) ;; *) bin_dir=$PWD/$bin_dir ;; esac
        config_dir=$(xdg_base "${XDG_CONFIG_HOME:-}" "$user_home/.config")/safehalt
        data_dir=$(xdg_base "${XDG_DATA_HOME:-}" "$user_home/.local/share")/safehalt
        state_dir=$(xdg_base "${XDG_STATE_HOME:-}" "$user_home/.local/state")/safehalt
        cache_dir=$(xdg_base "${XDG_CACHE_HOME:-}" "$user_home/.cache")/safehalt
        authorization='Regular user'
        config_mode=0600
        umask 077
        ;;
    system)
        bin_dir=/usr/local/bin
        config_dir=/usr/local/etc/safehalt
        data_dir=/usr/local/share/safehalt
        state_dir=/var/local/safehalt
        cache_dir=/var/local/safehalt/cache
        authorization='Administrator required'
        if [ "$uid" -eq 0 ]; then authorization='Administrator authorized'; fi
        config_mode=0644
        umask 022
        ;;
    portable)
        [ "$uid" -ne 0 ] || fail 'Portable mode does not require administrator privileges'
        printf 'Mode: Portable\nExecutable: %s/safehalt-next\nAction: run from the extracted package\n' "$package_dir"
        printf 'Configuration: package example (read-only)\nResources: bundled\nPersistence: none\nLibraries: linked into executable\nAuthorization: Regular user\n'
        if [ "$plan" = false ]; then printf 'Portable mode ready; no installation changes made.\n'; fi
        exit 0
        ;;
esac

installed=$bin_dir/safehalt-next
config_file=$config_dir/safehalt.conf
check_file() {
    if [ -L "$1" ] || { [ -e "$1" ] && [ ! -f "$1" ]; }; then
        fail "Refusing non-regular destination: $1"
    fi
}
for file in "$installed" "$config_file" "$data_dir/README.md" "$data_dir/LICENSE" "$data_dir/BUILD_INFO"; do
    check_file "$file"
done

action=install
if [ -f "$installed" ]; then
    if cmp -s -- "$package_dir/safehalt-next" "$installed" && [ -x "$installed" ]; then
        action=existing
    else
        action=update
    fi
fi
printf 'Mode: %s\nExecutable: %s\nConfiguration: %s\nResources: %s\nState: %s\nCache: %s\n' \
    "$mode" "$installed" "$config_file" "$data_dir" "$state_dir" "$cache_dir"
printf 'Libraries: linked into executable\nAuthorization: %s\nAction: %s\n' "$authorization" "$action"
if [ -f "$config_file" ]; then printf 'Existing configuration: preserve\n'; fi
[ "$plan" = false ] || exit 0

if [ "$mode" = system ]; then
    [ "$uid" -eq 0 ] || fail 'System installation requires explicit administrator authorization; rerun with sudo sh install.sh --mode system'
    # Do not create privileged files through symbolic-link directory components.
    for directory in "$bin_dir" "$config_dir" "$data_dir" "$state_dir" "$cache_dir"; do
        component=$directory
        while [ "$component" != / ]; do
            [ ! -L "$component" ] || fail "Symbolic-link system directory refused: $component"
            component=$(dirname "$component")
        done
    done
fi
[ "$action" != update ] || [ "$replace" = true ] || fail 'A different executable exists. Explicit replacement is required.'

for directory in "$bin_dir" "$config_dir" "$data_dir" "$state_dir" "$cache_dir"; do
    mkdir -p -- "$directory"
done
# Preserve settings during upgrades and install only files belonging to SafeHalt.
if [ ! -f "$config_file" ]; then
    install -m "$config_mode" -- "$package_dir/safehalt.conf" "$config_file"
fi
for file in README.md LICENSE BUILD_INFO; do
    install -m 0644 -- "$package_dir/$file" "$data_dir/$file"
done
if [ "$action" != existing ]; then
    install -m 0755 -- "$package_dir/safehalt-next" "$installed"
fi
printf 'Installation complete. The prebuilt binary, configuration and resources are ready.\n'
printf 'Installed executable: %s\n' "$installed"
