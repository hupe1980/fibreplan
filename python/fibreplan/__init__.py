"""Check broadband network plans of the German Gigabitförderung against the GIS-Nebenbestimmungen 5.1 and 6.0.

    import fibreplan

    report = fibreplan.check("netzplan.zip", edition="6.0", phase=4)
    print(report.text)
    for finding in report.findings:
        print(finding.severity, finding.key, finding.message)

Nothing leaves the computer. A report never says that a plan is accepted: the Projektträger decides.
"""

from __future__ import annotations

import json
import os
from collections.abc import Iterable, Mapping
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any, Literal, TypeAlias

from fibreplan import _native
from fibreplan._native import Error, __version__

__all__ = [
    "Counts",
    "Error",
    "Feature",
    "File",
    "Finding",
    "Layer",
    "Report",
    "__version__",
    "check",
]

File: TypeAlias = str | os.PathLike[str] | tuple[str, bytes]
"""A path to a file or a folder, or a file in memory as its name and content."""


@dataclass(frozen=True, slots=True)
class Layer:
    """The layer a finding is about."""

    kind: str | None
    """`Trenches`, `Ducts` and so on, as the Rust enum `LayerKind`; None for a layer that is not recognised."""
    section: str | None
    """The section of the GIS-Nebenbestimmungen, such as `4.9`."""
    title: str | None
    """The title in the GIS-Nebenbestimmungen, such as `Leerrohre`."""
    file: str | None
    """The name of the file in the plan."""


@dataclass(frozen=True, slots=True)
class Feature:
    """An object a finding names."""

    index: int
    """The record number in the file, from 0. The text counts from 1."""
    id: str | None
    position: tuple[float, float] | None
    """x and y (longitude and latitude) in the coordinates of the plan."""


@dataclass(frozen=True, slots=True)
class Finding:
    """A rule the plan breaks, or what reviewers ask about."""

    severity: Literal["error", "warning"]
    rule: str
    key: str
    """The rule with the variant of its text: stable, to switch on."""
    values: Mapping[str, Any] = field(hash=False)
    """The values that fill the text."""
    message: str
    layer: Layer | None
    field: str | None
    features: tuple[Feature, ...]


@dataclass(frozen=True, slots=True)
class Counts:
    """What the plan holds, to compare with the financial plan; None where the layer is missing."""

    survey_area: int | None
    tender_area: int | None
    end_users: int | None
    connection_points: int | None


@dataclass(frozen=True, slots=True)
class Report:
    """The findings on a plan, errors first."""

    edition: str
    phase: int
    lang: str
    summary: str
    findings: tuple[Finding, ...]
    counts: Counts
    text: str = field(repr=False)
    """The report as the command line prints it."""
    json: str = field(repr=False)
    """The report as JSON."""
    geojson: str = field(repr=False)
    """The findings as points at their places, to open in a GIS."""

    @property
    def errors(self) -> tuple[Finding, ...]:
        """The findings that break a rule."""
        return tuple(f for f in self.findings if f.severity == "error")

    @property
    def warnings(self) -> tuple[Finding, ...]:
        """The findings that reviewers ask about."""
        return tuple(f for f in self.findings if f.severity == "warning")

    @property
    def ok(self) -> bool:
        """True without errors; warnings may be there. It does not say that the plan is accepted."""
        return not self.errors

    def __str__(self) -> str:
        return self.text


def check(
    plan: File | Iterable[File],
    *,
    edition: Literal["5.1", "6.0"] | str,
    phase: int,
    before: File | Iterable[File] | None = None,
    lang: Literal["de", "en"] | str = "de",
) -> Report:
    """Check a plan against an edition of the GIS-Nebenbestimmungen in a phase.

    `plan` is a ZIP, a GeoJSON or CSV file, the parts of Shapefiles, a folder of these, or a list of several that
    make one plan; in 6.0 phase 3 the files of the digital construction supervision. A folder stands for its files,
    not for its subfolders. `edition` is named in the funding decision; `phase` is 1 Markterkundung, 2 Planung,
    3 Zwischennachweis or 4 Verwendungsnachweis. With `before`, the previous submission, ids that changed or are gone
    become warnings. `lang` is the language of the messages.

    Raises `Error` for a file that cannot be read as its type or a value out of range, `OSError` for a file that
    cannot be opened.
    """
    if isinstance(phase, bool) or not isinstance(phase, int) or not 1 <= phase <= 4:
        raise Error(f"unknown phase {phase!r}: 1 to 4")
    previous = None if before is None else _read(before, lang)
    text_of = _native.check(_read(plan, lang), previous, edition, phase, lang)
    return _report(*text_of)


def _read(given: File | Iterable[File], lang: str) -> _native.Plan:
    files: Any = given
    if isinstance(given, (str, os.PathLike)) or _in_memory(given):
        files = [given]
    plan = _native.Plan()
    empty = True
    for file in files:
        empty = False
        if isinstance(file, tuple):
            name, content = file
            plan.add(name, content, len(content), lang)
            continue
        path = Path(file)
        for part in sorted(p for p in path.iterdir() if p.is_file()) if path.is_dir() else [path]:
            # Of a point cloud, mesh or photo only the head is read: a scan may hold gigabytes.
            with part.open("rb") as stream:
                size = os.fstat(stream.fileno()).st_size
                limit = _native.head_len(str(part))
                plan.add(str(part), stream.read(-1 if limit is None else limit), size, lang)
    if empty:
        raise Error("no plan given: a ZIP, GeoJSON files or a folder")
    return plan


def _in_memory(files: object) -> bool:
    return isinstance(files, tuple) and len(files) == 2 and isinstance(files[0], str) and isinstance(files[1], bytes)


def _report(document: str, text: str, geojson: str) -> Report:
    data = json.loads(document)
    counts = data["counts"]
    return Report(
        edition=data["edition"],
        phase=data["phase"],
        lang=data["lang"],
        summary=data["summary"],
        findings=tuple(_finding(f) for f in data["findings"]),
        counts=Counts(
            survey_area=counts["surveyArea"],
            tender_area=counts["tenderArea"],
            end_users=counts["endUsers"],
            connection_points=counts["connectionPoints"],
        ),
        text=text,
        json=document,
        geojson=geojson,
    )


def _finding(f: dict[str, Any]) -> Finding:
    return Finding(
        severity=f["severity"],
        rule=f["rule"],
        key=f["key"],
        values=f["values"],
        message=f["message"],
        layer=Layer(**f["layer"]) if f["layer"] else None,
        field=f["field"],
        features=tuple(
            Feature(r["index"], r["id"], tuple(r["position"]) if r["position"] else None) for r in f["features"]
        ),
    )
