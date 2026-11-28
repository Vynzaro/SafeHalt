#!/bin/sh
# Interactive installer for the supplied prebuilt SafeHalt Next package.
set -eu

interactive=false
non_interactive=false
accept_terms=false
replace=false
accent=''
muted=''
warning=''
success=''
reset=''
enhanced=false
version='Prebuilt package'

fail() {
    printf '%s[ERROR]%s %s\n' "$warning" "$reset" "$1" >&2
    exit 1
}

cancel() {
    printf '\n%s[CANCELLED]%s No installation changes were made.\n' "$warning" "$reset"
    exit 3
}

screen() {
    [ "$interactive" = true ] || return 0
    if [ "$enhanced" = true ]; then
        printf '\033[2J\033[H'
        top_left='╭' top_right='╮' bottom_left='╰' bottom_right='╯' edge='│' bar='─'
    else
        top_left='+' top_right='+' bottom_left='+' bottom_right='+' edge='|' bar='-'
    fi
    width=${COLUMNS:-68}
    case "$width" in ''|*[!0-9]*) width=68 ;; esac
    if [ "$width" -lt 30 ]; then width=30; fi
    if [ "$width" -gt 96 ]; then width=96; fi
    rule=''
    index=0
    while [ "$index" -lt "$((width - 2))" ]; do
        rule=$rule$bar
        index=$((index + 1))
    done
    printf '%s%s%s%s\n' "$accent" "$top_left" "$rule" "$top_right"
    printf '%s %-*s %s\n' "$edge" "$((width - 4))" 'SAFEHALT  /  NEXT' "$edge"
    printf '%s %-*s %s\n' "$edge" "$((width - 4))" "$version" "$edge"
    printf '%s%s%s%s\n' "$bottom_left" "$rule" "$bottom_right" "$reset"
    printf '  %s%s%s\n' "$accent" "$1" "$reset"
    printf '  %sLINUX ENDPOINT SECURITY  /  EXPERIMENTAL%s\n\n' "$muted" "$reset"
}

prompt() {
    printf '  %s%s%s' "$accent" "$1" "$reset"
    IFS= read -r answer || cancel
}

terms_screen() {
    screen 'INSTALLATION  /  02 OF 04  /  TERMS AND SCOPE'
    printf '  %s[OK]%s Verified prebuilt package: %s\n\n' "$success" "$reset" "$package_arch"
    printf '%s\n' \
        '  SafeHalt is free software under GPL-3.0-or-later.' \
        '  The full license is included in LICENSE.' \
        '  This experimental version provides observation and simulation only.' \
        '  It does not run an antivirus, perform real protection operations,' \
        '  request elevated privileges, or contact reputation providers.' \
        '' \
        '  Installation copies the prebuilt program to a user-writable directory.' \
        '  No system packages, compilers or background services are installed.' \
        '' \
        '  Confirm that you have read this information and wish to continue.' \
        '  Continuing does not restrict your rights under the GPL license.' \
        '' \
        '  [R] Read the complete license' \
        '  [A] Accept and continue' \
        '  [D] Decline and exit' \
        ''
}

destination=${HOME:?HOME is not set}/.local/bin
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
        --non-interactive)
            non_interactive=true
            shift
            ;;
        --accept-terms)
            accept_terms=true
            shift
            ;;
        --help)
            printf '%s\n' 'Usage: sh install.sh [--dest DIRECTORY] [--replace]' \
                'Unattended: sh install.sh --non-interactive --accept-terms [--dest DIRECTORY] [--replace]'
            exit 0
            ;;
        *) fail "Unknown option: $1" ;;
    esac
done

if [ "$non_interactive" = true ]; then
    [ "$accept_terms" = true ] || fail 'Unattended installation requires --accept-terms'
elif [ -t 0 ] && [ -t 1 ]; then
    interactive=true
    if [ -z "${NO_COLOR+x}" ] && [ -n "${TERM:-}" ] && [ "$TERM" != dumb ]; then
        enhanced=true
        accent=$(printf '\033[1;38;5;45m')
        muted=$(printf '\033[38;5;245m')
        warning=$(printf '\033[1;38;5;214m')
        success=$(printf '\033[1;38;5;82m')
        reset=$(printf '\033[0m')
    fi
else
    fail 'Open an interactive terminal, or use --non-interactive --accept-terms'
fi

screen 'INSTALLATION  /  01 OF 04  /  PACKAGE CHECK'
[ -n "$destination" ] || fail 'Installation directory must not be empty'
[ "$(uname -s)" = Linux ] || fail 'This package is for Linux'
[ "$(id -u)" -ne 0 ] || fail 'Run the installer as a regular user, without sudo'

package_dir=$(CDPATH= cd "$(dirname "$0")" && pwd -P)
for required in safehalt-next TARGET_ARCH BUILD_INFO LICENSE SHA256SUMS; do
    [ -f "$package_dir/$required" ] || fail "Package is missing $required"
done

package_arch=$(cat "$package_dir/TARGET_ARCH")
case "$package_arch" in
    x86_64|aarch64) ;;
    *) fail 'Unsupported package architecture' ;;
esac
[ "$(uname -m)" = "$package_arch" ] || fail "This package requires $package_arch"

# Check the contents before writing anything outside the package directory.
printf '  Checking package integrity and architecture...\n'
if ! verification=$(cd "$package_dir" && sha256sum -c SHA256SUMS 2>&1); then
    printf '%s\n' "$verification" >&2
    fail 'Package checksum verification failed'
fi
package_version=$(awk -F= '$1 == "version" {print $2; exit}' "$package_dir/BUILD_INFO")
case "$package_version" in ''|*[!0-9A-Za-z.-]*) fail 'Invalid package version' ;; esac
version=v$package_version
printf '  %s[OK]%s Package verified (%s).\n' "$success" "$reset" "$package_arch"

if [ "$interactive" = true ]; then
    terms_screen
    while :; do
        prompt 'Select [R, A, D] > '
        case "$answer" in
            a|A) break ;;
            d|D|q|Q|'') cancel ;;
            r|R)
                screen 'LICENSE  /  GPL-3.0-OR-LATER'
                cat "$package_dir/LICENSE"
                printf '\n'
                prompt 'Press Enter to return to the installer > '
                terms_screen
                ;;
            *) printf '  Select R, A or D.\n' ;;
        esac
    done

    screen 'INSTALLATION  /  03 OF 04  /  LOCATION'
    printf '  Current destination:\n    %s\n\n' "$destination"
    printf '%s\n' '  [1] Use this location' '  [2] Choose another directory' '  [Q] Cancel' ''
    while :; do
        prompt 'Select [1, 2, Q] > '
        case "$answer" in
            1|'') break ;;
            2)
                prompt 'Directory (absolute or relative path) > '
                [ -n "$answer" ] || { printf '  A directory is required.\n'; continue; }
                case "$answer" in
                    '~/'*) destination="$HOME/${answer#??}" ;;
                    *) destination=$answer ;;
                esac
                break
                ;;
            q|Q) cancel ;;
            *) printf '  Select one of the displayed options.\n' ;;
        esac
    done
fi

installed=$destination/safehalt-next
if [ -L "$installed" ] || { [ -e "$installed" ] && [ ! -f "$installed" ]; }; then
    fail 'The destination is not a regular file'
fi
operation=install
if [ -f "$installed" ]; then
    if cmp -s -- "$package_dir/safehalt-next" "$installed" && [ -x "$installed" ]; then
        operation=existing
    else
        operation=update
        if [ "$interactive" = false ] && [ "$replace" = false ]; then
            fail 'A different binary exists. Use --replace to update it explicitly.'
        fi
    fi
fi

if [ "$interactive" = true ]; then
    screen 'INSTALLATION  /  04 OF 04  /  CONFIRM'
    printf '  Version:       %s\n  Architecture:  %s\n  Destination:   %s\n' "$version" "$package_arch" "$installed"
    printf '  Privileges:    regular user\n  Dependencies:  none beyond standard Linux utilities\n\n'
    if [ "$operation" = update ]; then
        printf '  %sAn existing executable will be replaced only with your approval.%s\n\n' "$warning" "$reset"
        printf '%s\n' '  [U] Confirm update' '  [Q] Cancel' ''
        while :; do
            prompt 'Select [U, Q] > '
            case "$answer" in u|U) break ;; q|Q|'') cancel ;; *) printf '  Select U or Q.\n' ;; esac
        done
    else
        if [ "$operation" = existing ]; then
            printf '  The same version is already installed. No replacement is needed.\n\n'
        fi
        printf '%s\n' '  [I] Continue installation' '  [Q] Cancel' ''
        while :; do
            prompt 'Select [I, Q] > '
            case "$answer" in i|I) break ;; q|Q|'') cancel ;; *) printf '  Select I or Q.\n' ;; esac
        done
    fi
fi

if [ "$operation" != existing ]; then
    mkdir -p -- "$destination"
    printf '  Copying the verified prebuilt executable...\n'
    install -m 0755 -- "$package_dir/safehalt-next" "$installed"
fi

screen 'INSTALLATION  /  COMPLETE'
printf '  %s[OK]%s SafeHalt Next is ready.\n\n' "$success" "$reset"
printf '  Installed executable: %s\n' "$installed"
"$installed" --version
printf '  No compiler or additional package installation required.\n'
if [ "$interactive" = true ]; then
    printf '\n  [L] Launch SafeHalt dashboard\n  [Q] Finish\n\n'
    printf '  %sSelect [L, Q] > %s' "$accent" "$reset"
    if IFS= read -r answer; then
        case "$answer" in l|L) exec "$installed" ui ;; esac
    fi
fi
