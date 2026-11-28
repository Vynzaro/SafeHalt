#!/usr/bin/env bash
# Build a distributable archive from an already compiled, native Linux binary.
set -euo pipefail

target=${1:?Rust target required}
arch=${2:?Package architecture required}
case "$target:$arch" in
    x86_64-unknown-linux-musl:x86_64|aarch64-unknown-linux-musl:aarch64) ;;
    *) printf 'Unsupported package target: %s:%s\n' "$target" "$arch" >&2; exit 1 ;;
esac
[[ $(uname -m) == "$arch" ]] || { echo 'Packaging needs a matching native runner' >&2; exit 1; }

repo_root=$(git rev-parse --show-toplevel)
rust_dir="$repo_root/rust"
binary="$rust_dir/target/$target/release/safehalt-next"
[[ -x "$binary" ]] || { echo 'Precompiled binary not found' >&2; exit 1; }
[[ -z $(git -C "$repo_root" status --porcelain -- rust docs LICENSE SECURITY.md SECURITY_MODEL.md .github/workflows/rust-foundation.yml) ]] || {
    echo 'Package only a clean source commit so that the included source matches the build' >&2
    exit 1
}

# Reject a package that needs a dynamic loader or shared library at runtime.
program_headers=$(readelf -lW "$binary")
dynamic_entries=$(readelf -dW "$binary")
if [[ "$program_headers" == *INTERP* || "$dynamic_entries" == *'(NEEDED)'* ]]; then
    echo 'The executable is not self-contained' >&2
    exit 1
fi

version_output=$("$binary" --version)
[[ "$version_output" == 'SafeHalt Next '* ]] || { echo 'Invalid version output' >&2; exit 1; }
version=${version_output#SafeHalt Next }
case "$version" in
    ''|*[!0-9A-Za-z.-]*) echo 'Invalid package version' >&2; exit 1 ;;
esac

package_name="safehalt-next-$version-linux-$arch"
stage=$(mktemp -d)
trap 'rm -rf -- "$stage"' EXIT
package_dir="$stage/$package_name"
dist_dir="$rust_dir/dist"
mkdir -p "$package_dir" "$dist_dir"

install -m 0755 "$binary" "$package_dir/safehalt-next"
install -m 0755 "$rust_dir/packaging/install.sh" "$package_dir/install.sh"
install -m 0644 "$rust_dir/packaging/README.md" "$package_dir/README.md"
install -m 0644 "$repo_root/LICENSE" "$package_dir/LICENSE"
install -m 0644 "$rust_dir/examples/safehalt.conf" "$package_dir/safehalt.conf"
printf '%s\n' "$arch" > "$package_dir/TARGET_ARCH"
printf 'version=%s\ntarget=%s\ncommit=%s\n' \
    "$version" "$target" "$(git -C "$repo_root" rev-parse HEAD)" > "$package_dir/BUILD_INFO"

git -C "$repo_root" archive --format=tar.gz --prefix=safehalt-next-source/ HEAD -- \
    rust docs LICENSE SECURITY.md SECURITY_MODEL.md .github/workflows/rust-foundation.yml \
    > "$package_dir/SOURCE.tar.gz"

(
    cd "$package_dir"
    sha256sum safehalt-next install.sh README.md LICENSE safehalt.conf TARGET_ARCH BUILD_INFO SOURCE.tar.gz > SHA256SUMS
)
tar -czf "$dist_dir/$package_name.tar.gz" -C "$stage" "$package_name"
(
    cd "$dist_dir"
    sha256sum "$package_name.tar.gz" > "$package_name.tar.gz.sha256"
    sha256sum -c "$package_name.tar.gz.sha256"
)

# Exercise the actual archive and installer, not just the original build.
mkdir "$stage/unpacked"
tar -xzf "$dist_dir/$package_name.tar.gz" -C "$stage/unpacked"
unpacked="$stage/unpacked/$package_name"
(cd "$unpacked" && sha256sum -c SHA256SUMS)
"$unpacked/safehalt-next" --version
export XDG_CONFIG_HOME="$stage/xdg-config"
export XDG_DATA_HOME="$stage/xdg-data"
export XDG_STATE_HOME="$stage/xdg-state"
export XDG_CACHE_HOME="$stage/xdg-cache"
sh "$unpacked/install.sh" --dest "$stage/installed" --non-interactive --accept-terms
[[ -f "$XDG_CONFIG_HOME/safehalt/safehalt.conf" && -f "$XDG_DATA_HOME/safehalt/LICENSE" ]]
[[ -d "$XDG_STATE_HOME/safehalt" && -d "$XDG_CACHE_HOME/safehalt" ]]
"$stage/installed/safehalt-next" doctor
"$stage/installed/safehalt-next" performance status
"$stage/installed/safehalt-next" test
printf '\n# Preserve user configuration on reinstall\n' >> "$XDG_CONFIG_HOME/safehalt/safehalt.conf"
sh "$unpacked/install.sh" --dest "$stage/installed" --non-interactive --accept-terms
grep -Fq 'Preserve user configuration on reinstall' "$XDG_CONFIG_HOME/safehalt/safehalt.conf"

# Check the global plan without modifying the CI runner's global filesystem.
system_plan=$(sh "$unpacked/install.sh" --mode system --plan)
[[ "$system_plan" == *'/usr/local/bin/safehalt-next'* && "$system_plan" == *'/usr/local/etc/safehalt/safehalt.conf'* && "$system_plan" == *'/var/local/safehalt'* ]]
if sh "$unpacked/install.sh" --mode system --non-interactive --accept-terms; then
    echo 'System installation unexpectedly succeeded without administrator authorization' >&2
    exit 1
fi
sh "$unpacked/install.sh" --mode portable --non-interactive --accept-terms

# Only the explicitly enabled, disposable hosted CI job may exercise system-wide
# installation. Normal contributor builds never request administrator access.
if [[ ${SAFEHALT_TEST_SYSTEM_INSTALL:-0} == 1 && ${GITHUB_ACTIONS:-false} == true ]]; then
    for path in /usr/local/bin/safehalt-next /usr/local/etc/safehalt /usr/local/share/safehalt /var/local/safehalt; do
        [[ ! -e "$path" && ! -L "$path" ]] || { echo "Unexpected existing system installation: $path" >&2; exit 1; }
    done
    sudo -n sh "$unpacked/install.sh" --mode system --non-interactive --accept-terms
    [[ -x /usr/local/bin/safehalt-next && -f /usr/local/etc/safehalt/safehalt.conf && -f /usr/local/share/safehalt/LICENSE && -d /var/local/safehalt/cache ]]
    [[ $(stat -c '%u' /usr/local/bin/safehalt-next) == 0 ]]
    /usr/local/bin/safehalt-next --version
    printf 'System-wide FHS installation verified on disposable CI runner.\n'
fi

# Exercise the full-screen wizard and dashboard on real pseudo-terminals.
# Python is used only by this CI test harness, never by the installed application.
python3 "$rust_dir/packaging/test-tui.py" "$unpacked" "$stage"

printf 'Package verified: %s\n' "$dist_dir/$package_name.tar.gz"
