# AGENTS.md

Checks network plans for the German federal broadband funding against the GIS-Nebenbestimmungen 5.1.

| Path | What |
|---|---|
| `src/spec.rs` | phases, layers and fields as the tables of edition 5.1 list them |
| `src/plan.rs` | the plan as read: layers, features, values, geometry |
| `src/read/` | ZIP, Shapefile (SHP and DBF) and GeoJSON, all from bytes |
| `src/check.rs` | the rules, findings and report |
| `src/geo.rs` | lengths on GRS 80 and a grid for positions near each other |
| `tools/make_test_plans.py` | writes the invented plans in `tests/data/` |

`just ci` runs everything CI runs; `just test-data` writes the test plans again.

## Rules

1. **The GIS-Nebenbestimmungen decide.** A rule cites the text or the table; a field required in a phase is the one
   marked there. Rules that reviewers apply beyond the text are warnings, never errors.
2. **Their words.** Messages use the terms of the GIS-Nebenbestimmungen, in German. A report never says "accepted".
3. **Never commit real plans.** They show networks and addresses. Test plans are invented by the script.
4. **No I/O, no C.** The library takes bytes and builds for `wasm32-unknown-unknown`.
5. **Damaged input is a finding or an error, never a panic.**
