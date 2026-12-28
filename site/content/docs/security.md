+++
title = "Security and privacy"
description = "A network plan is critical infrastructure. How fibreplan keeps it on your computer, and stays harmless on hostile files."
weight = 50
+++

A network plan shows where the fibre runs and which addresses it serves. fibreplan treats it as confidential, and
every file it reads as untrusted.

| Threat | Answer |
|---|---|
| The plan leaves your computer | the checker runs as WebAssembly in the browser. The module imports no functions, so it cannot reach the network; the page's content security policy allows connections only to its own origin and forms nowhere. CI checks both on every build |
| The plan leaves through the page script | the script fetches its own module and nothing else; CI rejects a second `fetch`, `XMLHttpRequest`, `WebSocket`, `EventSource` and `sendBeacon`. The JSON and GeoJSON downloads and the map are made in the tab: no tile server learns where the network lies |
| Report text runs as code | the checker inserts every message as text, never as HTML; CI rejects `innerHTML`, `eval` and their kind in its script |
| An archive that unpacks to gigabytes | all entries together unpack to at most 1 GiB; a deflate stream stops at the size its entry claims |
| A damaged or altered archive | every entry is compared with its CRC-32 checksum; one that does not match is an error, never read as if it were whole |
| A file that claims more than it holds | counts and offsets in ZIP, SHP and DBF are checked against the bytes before anything is allocated |
| A huge GeoJSON | read as a stream, straight into the layer: memory stays in proportion to the file |
| A point cloud of gigabytes | only its head is read: the first MByte of a point cloud or mesh, 256 KByte of a photo, whatever size the file claims |
| A photo that says more than it should | of its EXIF only the time and the GPS position are read; camera, owner, serial number and maker notes are never kept, and the report states only whether the position is in Germany |
| A previous submission left behind | the page drops the plan and the previous submission before every check; nothing of one check is left in the module for the next |
| A plan built to be slow | reference chains and cycles are found in linear time; the checks that compare lines have a budget and name themselves as skipped when it runs out |
| A file name with terminal escapes | control characters in names and values are escaped in the text report; the list of extra files names at most 20 |
| Damaged input | a finding or an error, never a panic: every reader is fuzzed, and the library forbids `unsafe` code. In Python a panic would be an exception, never the end of the process |
| A compromised dependency | three runtime dependencies, all pure Rust; `cargo deny` checks licences and advisories in CI. The Python package needs no other package; crates.io and PyPI take releases only from the release workflow, by its identity, without stored tokens |

## The page and the GIS-Nebenbestimmungen 6.0

Section 2.6 of edition 6.0 requires that project data, geodata included, is processed only in the EU or EEA and with
no provider subject to a third country's access law such as the US CLOUD Act. The checker's page is served by GitHub
Pages, but it only delivers the code: the plan is read and checked on your computer and is never sent. If your
documentation of 2.6 should name no such provider at all, use the [command line](@/docs/command-line.md), or serve
the page's static files from your own server.

## Not an approval

fibreplan checks what the GIS-Nebenbestimmungen say can be checked from the files. The Projektträger decides whether a
plan is accepted. Report a rule you believe is wrong as an issue that cites the text; please never attach a real plan,
nor a report of one: reports carry ids and the positions of the objects to 0.1 m.

## Reporting a vulnerability

See [SECURITY.md](https://github.com/hupe1980/fibreplan/blob/main/SECURITY.md).
