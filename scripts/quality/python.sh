#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
export COVERAGE_RCFILE="$PWD/scripts/quality/python.coveragerc"
out=target/quality/python
mkdir -p "$out"
python3 -m coverage erase
python3 -m coverage run -m unittest discover -s benchmarks
python3 -m coverage combine
python3 -m coverage report -m
python3 -m coverage json -o "$out/details.json"
python3 -m coverage html -d "$out/html"
python3 - "$out" <<'PY'
import json, sys
from pathlib import Path
out = Path(sys.argv[1])
files = json.loads((out / "details.json").read_text())["files"]
reports = {}
for path, detail in files.items():
    stats = detail["summary"]
    reports[path] = {
        "lines": [stats["covered_lines"], stats["num_statements"]],
        "branches": [stats["covered_branches"], stats["num_branches"]],
    }
(out.parent / "python.json").write_text(json.dumps(reports, indent=2) + "\n")
PY
