"""The `fibreplan` command: the options and exit statuses of the Rust one."""

from __future__ import annotations

import argparse
import os
import sys
from collections.abc import Sequence

import fibreplan


def _parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        prog="fibreplan",
        description="Check a network plan against the GIS-Nebenbestimmungen of the German broadband funding.",
        epilog="Exit status: 0 no errors (warnings may be present), 1 errors, 2 usage or unreadable file. "
        "The report uses the terms of the GIS-Nebenbestimmungen. It never says a plan is accepted.",
        allow_abbrev=False,
    )
    add = parser.add_argument
    add(
        "plan",
        nargs="+",
        help="a ZIP, GeoJSON or CSV files, the parts of Shapefiles, or folders of these; several make one plan",
    )
    add("-e", "--edition", required=True, choices=["5.1", "6.0"], help="edition of the GIS-Nebenbestimmungen")
    add(
        "-p",
        "--phase",
        required=True,
        type=int,
        choices=[1, 2, 3, 4],
        help="1 Markterkundung, 2 Planung, 3 Zwischennachweis, 4 Verwendungsnachweis",
    )
    add(
        "-b",
        "--before",
        action="append",
        metavar="PLAN",
        help="the previous submission: ids that changed or are gone become warnings",
    )
    add("-f", "--format", choices=["text", "json", "geojson"], default="text", help="text (default)")
    add("-l", "--lang", choices=["de", "en"], default="de", help="language of the report: de (default) or en")
    add("-V", "--version", action="version", version=f"fibreplan {fibreplan.__version__}")
    return parser


def main(argv: Sequence[str] | None = None) -> int:
    """Run the command and return its exit status."""
    args = _parser().parse_args(argv)
    try:
        report = fibreplan.check(args.plan, edition=args.edition, phase=args.phase, before=args.before, lang=args.lang)
    except (fibreplan.Error, OSError) as error:
        print(f"fibreplan: {error}", file=sys.stderr)
        return 2
    output = {"text": report.text, "json": report.json + "\n", "geojson": report.geojson + "\n"}[args.format]
    try:
        # UTF-8 on every system, as the Rust command writes it.
        sys.stdout.buffer.write(output.encode())
        sys.stdout.flush()
    except BrokenPipeError:
        # `| head` closed the pipe: nothing more to say, also not when the interpreter flushes at its end.
        os.dup2(os.open(os.devnull, os.O_WRONLY), sys.stdout.fileno())
    return 0 if report.ok else 1


if __name__ == "__main__":
    sys.exit(main())
