"""Publish component coverage and reject regressions without rounding percentages."""

import argparse
import json
from fractions import Fraction
from pathlib import Path

METRICS = ("lines", "branches", "regions")


def ratio(pair):
    if pair is None or pair == [0, 0]:
        return None
    covered, total = pair
    if type(covered) is not int or type(total) is not int or not 0 <= covered <= total:
        raise ValueError(f"Invalid coverage counts: {pair}")
    return Fraction(covered, total)


def describe(pair):
    rate = ratio(pair)
    if rate is None:
        return "Unavailable" if pair is None else "No sites"
    return f"{pair[0]}/{pair[1]} ({100 * float(rate):.2f}%)"


def read(path):
    groups = json.loads(path.read_text())
    if not groups:
        raise ValueError(f"{path} contains no components")
    for name, metrics in groups.items():
        if ratio(metrics["lines"]) is None or "branches" not in metrics:
            raise ValueError(f"Incomplete coverage data for {name}")
    return groups


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("report", type=Path)
    parser.add_argument("--base", type=Path)
    parser.add_argument("--summary", type=Path)
    parser.add_argument("--minimum", help="component group from minimums.json")
    args = parser.parse_args()
    current = read(args.report)
    base = read(args.base) if args.base else {}
    if args.minimum:
        floors = json.loads(Path(__file__).with_name("minimums.json").read_text())[args.minimum]
        for name, percentages in floors.items():
            row = base.setdefault(name, {})
            for key, percent in zip(METRICS, percentages):
                old = ratio(row.get(key))
                if percent is not None and (old is None or old < Fraction(percent, 100)):
                    row[key] = [percent, 100]
    table = ["| Component | Lines | Branches | Regions |", "| --- | ---: | ---: | ---: |"]
    errors = []
    for name in sorted(base.keys() | current.keys()):
        if name not in current:
            errors.append(f"{name} missing from coverage report")
            continue
        row = current[name]
        cells = [describe(row[k]) if k in row else "—" for k in METRICS]
        table.append(f"| {name} | " + " | ".join(cells) + " |")
        for key, pair in base.get(name, {}).items():
            before = ratio(pair)
            after = ratio(row.get(key))
            if before is not None and (after is None or after < before):
                errors.append(
                    f"{name} {key} fell from {describe(pair)} to {describe(row.get(key))}"
                )
    table.extend(["", *errors])
    markdown = "\n".join(table) + "\n"
    print(markdown)
    if args.summary:
        with args.summary.open("a") as file:
            file.write(markdown)
    if errors:
        raise SystemExit("\n".join(errors))


if __name__ == "__main__":
    main()
