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

for client in clients/desktop-*; do
    [ -d "$client" ] || continue
    printf 'Checking %s\n' "$client" >&2
    for file in Cargo.toml Cargo.lock; do
        if [ ! -f "$client/$file" ]; then
            echo "Missing $client/$file" >&2
            exit 1
        fi
    done
    cargo deny --locked --all-features --config deny.toml \
        --manifest-path "$client/Cargo.toml" check advisories sources
    # Reuse the advisory database just refreshed by the root audit.
    cargo audit --no-fetch --file "$client/Cargo.lock" --deny unsound --deny yanked
done
