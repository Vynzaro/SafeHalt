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
printf '%s\n' "$arch" > "$package_dir/TARGET_ARCH"
printf 'version=%s\ntarget=%s\ncommit=%s\n' \
    "$version" "$target" "$(git -C "$repo_root" rev-parse HEAD)" > "$package_dir/BUILD_INFO"

git -C "$repo_root" archive --format=tar.gz --prefix=safehalt-next-source/ HEAD -- \
    rust docs LICENSE SECURITY.md SECURITY_MODEL.md .github/workflows/rust-foundation.yml \
    > "$package_dir/SOURCE.tar.gz"

(
    cd "$package_dir"
    sha256sum safehalt-next install.sh README.md LICENSE TARGET_ARCH BUILD_INFO SOURCE.tar.gz > SHA256SUMS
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
sh "$unpacked/install.sh" --dest "$stage/installed" --non-interactive --accept-terms
"$stage/installed/safehalt-next" doctor
"$stage/installed/safehalt-next" performance status
"$stage/installed/safehalt-next" test
sh "$unpacked/install.sh" --dest "$stage/installed" --non-interactive --accept-terms

# Exercise the default installer and dashboard in real pseudo-terminals.
printf -v wizard_command 'sh %q --dest %q' "$unpacked/install.sh" "$stage/wizard-installed"
printf 'a\n1\ni\nl\n3\n\nq\n' | \
    env -u NO_COLOR TERM=xterm-256color COLUMNS=68 script -qec "$wizard_command" /dev/null \
    > "$stage/wizard.log"
[[ -x "$stage/wizard-installed/safehalt-next" ]]
grep -Fq 'TERMS AND SCOPE' "$stage/wizard.log"
grep -Fq 'INSTALLATION  /  COMPLETE' "$stage/wizard.log"
grep -Fq 'ENGINE STATUS' "$stage/wizard.log"
grep -Fq 'SafeHalt session closed' "$stage/wizard.log"
grep -Fq $'\033[1;38;5;45m' "$stage/wizard.log"

printf -v decline_command 'sh %q --dest %q' "$unpacked/install.sh" "$stage/declined"
if printf 'd\n' | env NO_COLOR=1 TERM=xterm-256color script -qec "$decline_command" /dev/null > "$stage/decline.log"; then
    echo 'Declining installation unexpectedly succeeded' >&2
    exit 1
else
    [[ $? -eq 3 ]]
fi
[[ ! -e "$stage/declined" ]]
grep -Fq 'No installation changes were made' "$stage/decline.log"
if grep -Fq $'\033' "$stage/decline.log"; then
    echo 'NO_COLOR output unexpectedly contains terminal control sequences' >&2
    exit 1
fi

printf -v dashboard_command '%q' "$stage/wizard-installed/safehalt-next"
printf 'q\n' | env NO_COLOR=1 TERM=xterm-256color script -qec "$dashboard_command" /dev/null > "$stage/dashboard.log"
grep -Fq 'DASHBOARD' "$stage/dashboard.log"
grep -Fq 'SafeHalt session closed' "$stage/dashboard.log"
printf 'Interactive installer, decline path, launch, and dashboard verified.\n'

printf 'Package verified: %s\n' "$dist_dir/$package_name.tar.gz"
