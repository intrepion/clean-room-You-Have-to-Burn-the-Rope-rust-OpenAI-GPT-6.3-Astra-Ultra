"""Summarize the Kotlin and JNI host checks. Run via android/check.sh --coverage."""

import gzip
import json
import subprocess
import sys
import tempfile
import xml.etree.ElementTree as ET
from pathlib import Path
from zipfile import ZipFile


def kotlin(out):
    # Analyze the exact classes used by the JVM, excluding the Kotlin runtime,
    # test programs and the Activity that requires an Android window.
    with tempfile.TemporaryDirectory() as folder, ZipFile(out / "android.jar") as jar:
        for name in jar.namelist():
            if (
                name.startswith("dev/intrepion/bellwake/")
                and name.endswith(".class")
                and Path(name).stem.split("$")[0] not in {"MainActivity", "BridgeKt", "OfflineKt"}
            ):
                jar.extract(name, folder)
        subprocess.run(
            [
                "java",
                "-jar",
                "cli.jar",
                "report",
                "BridgeKt.exec",
                "OfflineKt.exec",
                "--classfiles",
                folder,
                "--xml",
                "jacoco.xml",
            ],
            cwd=out,
            check=True,
        )
    xml = ET.parse(out / "jacoco.xml")
    sources = {src.get("name") for src in xml.findall("package/sourcefile")}
    expected = {p.name for p in Path("android/src/main/kotlin").rglob("*.kt")} - {"MainActivity.kt"}
    if sources != expected:
        raise SystemExit(f"Unexpected Kotlin coverage sources: {sources}, expected {expected}")
    totals = {}
    for label, kind in (("lines", "LINE"), ("branches", "BRANCH")):
        counter = xml.find(f"counter[@type='{kind}']")
        covered = int(counter.attrib["covered"])
        totals[label] = [covered, covered + int(counter.attrib["missed"])]
    return totals


def jni(out):
    subprocess.run(
        ["gcov", "--json-format", "--branch-probabilities", "jni.gcda"], cwd=out, check=True
    )
    with gzip.open(out / "jni.gcov.json.gz") as report:
        (code,) = json.load(report)["files"]
    if not code["file"].endswith("jni.c") or not code["lines"]:
        raise SystemExit("No JNI host coverage data")
    lines = code["lines"]
    branches = [branch for line in lines for branch in line["branches"]]
    return {
        "lines": [sum(line["count"] > 0 for line in lines), len(lines)],
        "branches": [sum(branch["count"] > 0 for branch in branches), len(branches)],
    }


if __name__ == "__main__":
    out = Path(sys.argv[1])
    report = json.dumps({"kotlin/host": kotlin(out), "c/jni-host": jni(out)})
    (out.parent / "kotlin.json").write_text(report + "\n")
    print(report)
