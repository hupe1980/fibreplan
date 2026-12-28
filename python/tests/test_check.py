"""The Python package against the test plans of the crate."""

import json
import pickle
import subprocess
import sys
import tracemalloc
import zipfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import pytest

import fibreplan

DATA = Path(__file__).resolve().parents[2] / "tests" / "data"
PLAN = DATA / "plan-6.0.zip"


def test_a_clean_plan() -> None:
    report = fibreplan.check(PLAN, edition="6.0", phase=4)
    assert report.ok and report.findings == () and report.lang == "de"
    assert report.counts.connection_points == 2
    assert str(report) == report.text and "0 Fehler" in report.summary
    assert json.loads(report.geojson)["features"] == []


def test_findings_are_typed() -> None:
    report = fibreplan.check(DATA / "loose-end.zip", edition="5.1", phase=4, lang="en")
    assert report.ok and len(report.warnings) == 3
    first = report.findings[0]
    assert (first.severity, first.rule, first.key) == ("warning", "LooseEnd", "LooseEnd")
    assert first.layer == fibreplan.Layer("Trenches", "3.2.2.1", "Trassenbau", "3.2.2.1 Trassenbau")
    assert first.features[0].id == "4" and first.features[0].index == 3
    assert first.features[0].position == pytest.approx((9.504, 51.001))
    assert pickle.loads(pickle.dumps(report)) == report
    assert isinstance(hash(report), int)


def test_every_way_to_give_a_plan(tmp_path: Path) -> None:
    with zipfile.ZipFile(PLAN) as archive:
        archive.extractall(tmp_path)
    parts = [(p.name, p.read_bytes()) for p in tmp_path.iterdir()]
    for plan in (
        str(PLAN),
        tmp_path,
        [tmp_path],
        ("netz.zip", PLAN.read_bytes()),
        parts,
        iter(parts),
        tuple(tmp_path.iterdir()),
    ):
        assert fibreplan.check(plan, edition="6.0", phase=4).findings == ()


def test_the_previous_submission() -> None:
    report = fibreplan.check(PLAN, edition="6.0", phase=4, before=DATA / "plan.zip")
    assert [f.key for f in report.findings] == ["CheckSkipped.previous"]


def test_a_delivery_is_read_from_heads() -> None:
    report = fibreplan.check(DATA / "delivery", edition="6.0", phase=3)
    assert report.errors == ()


def test_of_a_scan_only_the_head_is_read(tmp_path: Path) -> None:
    scan = tmp_path / "scan.las"
    scan.write_bytes((DATA / "delivery" / "scan.las").read_bytes())
    with scan.open("r+b") as f:
        f.truncate(3 << 30)
    tracemalloc.start()
    fibreplan.check(scan, edition="6.0", phase=3)
    peak = tracemalloc.get_traced_memory()[1]
    tracemalloc.stop()
    assert peak < 8 << 20


def test_threads_share_a_plan_file() -> None:
    with ThreadPoolExecutor(4) as pool:
        reports = list(pool.map(lambda _: fibreplan.check(PLAN, edition="6.0", phase=4, before=PLAN), range(16)))
    assert all(r == reports[0] for r in reports)


def test_refusals() -> None:
    for arguments, says in (
        ({"plan": PLAN, "edition": "7.0", "phase": 4}, "7.0"),
        ({"plan": PLAN, "edition": "6.0", "phase": 5}, "1 to 4"),
        ({"plan": PLAN, "edition": "6.0", "phase": True}, "1 to 4"),
        ({"plan": PLAN, "edition": "6.0", "phase": 4, "lang": "fr"}, "fr"),
        ({"plan": [], "edition": "6.0", "phase": 4}, "no plan"),
        ({"plan": ("netz.zip", b"PK"), "edition": "6.0", "phase": 4}, "netz.zip"),
        ({"plan": ("netz.gpkg", b""), "edition": "6.0", "phase": 4}, "netz.gpkg"),
    ):
        with pytest.raises(fibreplan.Error, match=says):
            fibreplan.check(**arguments)  # type: ignore[arg-type]
    assert issubclass(fibreplan.Error, ValueError)
    with pytest.raises(FileNotFoundError):
        fibreplan.check("nowhere.zip", edition="6.0", phase=4)


def run(*args: object) -> subprocess.CompletedProcess[bytes]:
    return subprocess.run([sys.executable, "-m", "fibreplan", *map(str, args)], capture_output=True)


def test_the_command() -> None:
    clean = run("-e", "6.0", "-p", 4, PLAN)
    assert (clean.returncode, clean.stderr) == (0, b""), clean
    assert clean.stdout.decode().startswith("GIS-NB 6.0, Phase 4 (Verwendungsnachweis): 0 Fehler")
    errors = run("-e", "5.1", "-p", 2, "-f", "json", "-l", "en", DATA / "incomplete.zip")
    assert errors.returncode == 1 and json.loads(errors.stdout)["errors"] > 0
    for usage in (("-e", "6.0", PLAN), ("-e", "6.0", "-p", 4, "nowhere.zip"), ("-e", "6.0", "-p", 5, PLAN)):
        refused = run(*usage)
        assert refused.returncode == 2 and refused.stdout == b"" and b"fibreplan: " in refused.stderr
    assert run("--version").stdout.decode().strip() == f"fibreplan {fibreplan.__version__}"
