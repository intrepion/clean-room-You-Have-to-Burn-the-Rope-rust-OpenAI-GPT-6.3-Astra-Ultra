#!/bin/sh
# Use the same checks on the current checkout, a pushed snapshot, and in CI.
set -eu

root=${1:-"$(dirname "$0")/.."}
cd "$root"
for tool in npm cargo cargo-audit cargo-deny; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "Missing $tool. See docs/dependency-security.md for setup." >&2
        exit 1
    fi
done

# No build or install scripts need to run to audit the lockfiles.
(cd web && npm audit --package-lock-only --ignore-scripts --audit-level=moderate)
cargo audit --deny unsound --deny yanked
cargo deny --locked --all-features check advisories sources
