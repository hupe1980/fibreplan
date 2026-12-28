+++
title = "fibreplan"
template = "index.html"

[extra]
lang = "en"
alternates = [{ lang = "en", path = "@/_index.md" }, { lang = "de", path = "@/deutsch.md" }]
software = "Checks broadband network plans of the German Gigabit funding against the GIS-Nebenbestimmungen 5.1 and 6.0: layers, required fields per phase, values, references, geometry, ids across phases, and the digital construction supervision (dBÜ) of phase 3. In the browser without upload, on the command line, from Python, or as a Rust library."
eyebrow = "Free · open source · nothing uploaded"
h1 = "Check your network plan"
h1_accent = "before the Projektträger does"
lede = "fibreplan checks the Shapefiles, GeoJSON or CSV of a funded broadband network, and the scans of the digital construction supervision, against the GIS-Nebenbestimmungen 5.1 and 6.0, for the phase you submit in. Each finding names the layer, the field and the objects, in the words of the text."
sample = "**A report** for edition 6.0, phase 4."
stats_label = "At a glance"
steps_title = "Three steps"
features_title = "Why fibreplan"
docs_title = "Documentation"
faq_title = "Questions"
closing = "Find the findings before the review does"
cta = [
  { label = "Check a plan in the browser", page = "@/checker-en.md" },
  { label = "Get started", page = "@/docs/getting-started.md" },
  { label = "GitHub", url = "https://github.com/hupe1980/fibreplan" },
]

[[extra.stats]]
value = "5.1 + 6.0"
label = "both editions in force, each with its own tables"

[[extra.stats]]
value = "54"
label = "rules, each with its basis in the text"

[[extra.stats]]
value = "0 bytes"
label = "of your plan sent anywhere"

[[extra.stats]]
value = "9 + 5"
label = "layers and auxiliary tables of 6.0, every reference resolved"

[[extra.steps]]
title = "Choose edition and phase"
text = "The grant notice names the edition; the phase is the step you submit for."

[[extra.steps]]
title = "Drop the plan"
text = "A ZIP of Shapefiles or GeoJSON, the GeoJSON files themselves, the folder your GIS exported, or in 6.0 phase 3 the folder of a scan. Add the previous submission to see ids that changed."

[[extra.steps]]
title = "Fix what it finds"
text = "Fehler break the text, Hinweise are what reviewers ask about. See each at its place on the map, and save the report as JSON or the findings as GeoJSON for QGIS."

[[extra.features]]
title = "The text decides"
text = "Every error cites a section or table of the GIS-Nebenbestimmungen. What reviewers ask beyond the text is a warning, never an error."

[[extra.features]]
title = "Both editions"
text = "5.1 with Shapefiles, the address list as CSV and four phases. 6.0 with GeoJSON in WGS84, five auxiliary tables and their references, and in phase 3 the dBÜ delivery: point cloud, trajectory, mesh, photos, vector data."

[[extra.features]]
title = "Nothing uploaded"
text = "The checker runs as WebAssembly in your browser. The module cannot reach the network, and the page may connect to no other server."

[[extra.features]]
title = "Findings you can forward"
text = "In German, the wording of the text, or in English with its names kept (Trassenbau, lae_kabel, HÜP/ApL). Each finding names layer, field, objects and place, and carries a stable key with typed values for your own tools. A report never says a plan is accepted."

[[extra.features]]
title = "Hostile files stay harmless"
text = "Archives unpack to at most 1 GiB, GeoJSON is streamed, every reader is fuzzed. A damaged file is a finding, never a crash."

[[extra.features]]
title = "For scripts and CI"
text = "A command line with text, JSON or GeoJSON output and exit codes, a Python package with typed findings, and a Rust library that does no I/O. Three dependencies, all pure Rust."

[[extra.faq]]
q = "What are the GIS-Nebenbestimmungen?"
a = "The rules for the network plans of broadband projects funded by the German federal Gigabit programme. They set the layers of a plan, the fields required in each phase, the allowed values, the file format and the coordinate system. Edition 5.1 dates from April 2023, edition 6.0 from 30 November 2026."

[[extra.faq]]
q = "Which edition applies to my project?"
a = "The one your grant notice (Zuwendungsbescheid) names. Both editions are in use for years. fibreplan has no default: you choose, and if the plan fits the other edition, the report says so first."

[[extra.faq]]
q = "Is my network plan uploaded?"
a = "No. The checker runs in your browser with WebAssembly. The module has no way to reach the network and the page's content security policy forbids connections to other servers. The site is hosted on GitHub Pages, which only delivers the code; if you must avoid that too, use the command line."

[[extra.faq]]
q = "What is the difference between a Fehler and a Hinweis?"
a = "A Fehler breaks the text or a table: a required field is missing, a value is not allowed, a reference points to nothing. A Hinweis is what reviewers commonly ask about, such as a line ending nowhere or a cable not laid along a duct. The command line exits with 1 only on a Fehler."

[[extra.faq]]
q = "Does fibreplan check what the Projektträger's checklist asks about?"
a = "For edition 5.1, yes: all five anomalies its checklist names, each as a Hinweis with its place. Line ends that touch nothing, several HÜP/ApL at one building, lines off their route, new cables without a duct, and new trenches where a duct already lies. Mark overhead cables in v_a_sonst, as the checklist advises, and they are not asked about."

[[extra.faq]]
q = "Can I check phase 3 of edition 6.0, the digital construction supervision (dBÜ)?"
a = "Phase 1 is entered on the Projektträger's online platform: there is no file, and fibreplan says so in a Hinweis. In phase 3 the digital construction supervision (dBÜ) replaces the plan, and fibreplan checks its delivery: point cloud, trajectory, mesh, photos and vector data of each scan."

[[extra.faq]]
q = "How do I check a plan exported from QGIS?"
a = "Export each layer as a Shapefile (5.1, EPSG:4258) or GeoJSON (6.0, EPSG:4326) into one folder and drop the folder on the checker, or name it on the command line. For the submission under 5.1, pack only the SHP, SHX, DBF and PRJ files into one ZIP."

[[extra.faq]]
q = "Why is a .cpg file a Fehler under 5.1?"
a = "Edition 5.1 (1.2) allows only SHP, SHX, DBF and PRJ in the archive: no further files. QGIS and ArcGIS write a .cpg, and often .qmd, .sbn or .shp.xml, next to each layer; macOS adds __MACOSX when zipping. fibreplan still reads the .cpg for the umlauts and names every such file in one Fehler, so you know what to leave out. Edition 6.0 has no such rule: there it is a Hinweis."

[[extra.faq]]
q = "Can I see the findings on a map?"
a = "Yes. The checker draws the plan and its findings in your browser, without a background map, so no map service learns where the network lies. Or save Findings as GeoJSON, or run fibreplan with --format geojson, and open the file in QGIS over your plan. Each finding is a point at its place, such as a line end that touches nothing; trench, duct and cable ending at one place share it."

[[extra.faq]]
q = "Can I get the findings in English?"
a = "Yes. Use the English checker page, or run fibreplan with --lang en. Names stay as the GIS-Nebenbestimmungen write them: layer titles such as Trassenbau, field names such as lae_kabel, codes and phase names. The German text is authoritative. In JSON each finding also has a stable key and typed values, so other tools can show it in any language."

[[extra.faq]]
q = "Does a clean report mean the plan will be accepted?"
a = "No. The Projektträger decides. fibreplan checks what can be checked from the files; a clean report reads 0 Fehler, 0 Hinweise and nothing more."

[[extra.faq]]
q = "Is fibreplan free?"
a = "Yes: open source under MIT or Apache-2.0, for the browser, the command line, Python and Rust. It is not an official tool of the federal government or the Projektträger."
+++
