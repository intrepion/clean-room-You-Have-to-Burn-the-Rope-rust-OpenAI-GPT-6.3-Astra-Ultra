#!/usr/bin/env bash
# Compare each component with the same toolchain and host on both sides of a PR.
set -euo pipefail
cd "$(dirname "$0")/../.."
group=${1:?Usage: scripts/quality/check.sh rust|web|python|swift|kotlin [base-revision]}
case "$group" in
    rust|web|python|swift|kotlin) ;;
    *) echo "Unknown coverage group $group" >&2; exit 2 ;;
esac
out="$PWD/target/quality"
mkdir -p "$out"

collect() {
    case "$group" in
        rust) python3 -B scripts/quality/rust.py ;;
        python) scripts/quality/python.sh ;;
        web) (cd web && npm run coverage) ;;
        swift) ios/check.sh --coverage ;;
        kotlin) android/check.sh --coverage ;;
    esac
}

summary="$out/$group.md"
report=(python3 -B scripts/quality/report.py "$out/$group.json" --summary "$summary" --minimum "$group")
if [[ -n ${2:-} ]]; then
    commit=$(git rev-parse --verify --end-of-options "$2^{commit}")
    if git cat-file -e "$commit:scripts/quality/check.sh" 2>/dev/null; then
        tmp=$(mktemp -d)
        trap 'rm -rf -- "$tmp"' EXIT
        git archive "$commit" | tar -x -C "$tmp"
        (
            cd "$tmp"
            if [[ $group == web ]]; then
                (cd web && npm ci && npx playwright install --only-shell chromium)
            fi
            collect
            cp "target/quality/$group.json" "$out/$group-base.json"
        )
        report+=(--base "$out/$group-base.json")
        # Release build products before building the second set of clients.
        rm -rf -- "$tmp"
        trap - EXIT
    else
        echo "This revision predates the coverage suite. Using the initial floors."
    fi
fi
collect
: > "$summary"
status=0
"${report[@]}" || status=$?
if [[ -n ${GITHUB_STEP_SUMMARY:-} ]]; then
    cat "$summary" >> "$GITHUB_STEP_SUMMARY"
fi
exit "$status"
