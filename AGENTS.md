# AGENTS.md

Checks network plans for the German federal broadband funding against the GIS-Nebenbestimmungen 5.1 and 6.0.

| Path | What |
|---|---|
| `src/spec/` | editions, phases, layers and fields as the tables of 5.1 (`v5_1.rs`) and 6.0 (`v6_0.rs`) list them |
| `src/plan.rs` | the plan as read: layers, features, values, geometry |
| `src/read/` | ZIP, Shapefile (SHP and DBF, Windows-1252) and streamed GeoJSON, all from bytes |
| `src/check/` | the rules, findings and report (`mod.rs`), references and cycles (`relations.rs`), lines and sites (`network.rs`), JSON and findings GeoJSON (`json.rs`) |
| `src/geo.rs` | lengths on GRS 80, a grid for positions near each other, line pieces for "runs along" |
| `src/bin/fibreplan.rs` | the command line |
| `web/` | the checker as WebAssembly with a plain C ABI and no imports |
| `site/` | the Zola documentation site; `site/static/checker.js` drives the WebAssembly checker |
| `fuzz/` | cargo-fuzz targets for every reader |
| `tools/make_test_plans.py` | writes the invented plans in `tests/data/` |
| `tools/check_site.py` | checks that the page can send nothing: no wasm imports, no HTML sinks, no network API but its own fetch, a strict CSP |

`just ci` runs everything CI runs, `just serve` the site, `just fuzz` every fuzz target; `just test-data` writes the
test plans again.

## Rules

1. **The GIS-Nebenbestimmungen decide.** A rule cites the text or the table; a field required in a phase is the one
   marked there. Rules that reviewers apply beyond the text are warnings, never errors.
2. **Their words.** Messages use the terms of the GIS-Nebenbestimmungen. German is authoritative; English, from the
   same key and values, keeps the names (layers, fields, codes, *HÜP/ApL*, phases). A report never says "accepted".
3. **Never commit real plans.** They show networks and addresses. Test plans are invented by the script.
4. **No I/O, no C.** The library takes bytes and builds for `wasm32-unknown-unknown`.
5. **Damaged input is a finding or an error, never a panic.**
6. **The page sends nothing.** The WebAssembly module imports nothing, the script writes text and never HTML, and the
   CSP allows connections only to the page's own origin.
