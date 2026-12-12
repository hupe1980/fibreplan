"""Writes the invented test plans in tests/data: a small network that meets edition 5.1 in phase 4, and the same
network for edition 6.0 (GeoJSON in WGS84, with the auxiliary tables).

Run with `python3 -I tools/make_test_plans.py`. Only the standard library is used. Every place, name and number is
invented.
"""

import io
import json
import struct
import zipfile
from pathlib import Path

OUT = Path(__file__).resolve().parent.parent / "tests" / "data"

PRJ = (
    'GEOGCS["GCS_ETRS_1989",DATUM["D_ETRS_1989",SPHEROID["GRS_1980",6378137.0,298.257222101]],'
    'PRIMEM["Greenwich",0.0],UNIT["Degree",0.0174532925199433]]'
)

# Five sites in an invented village: PoP, distributor, two buildings.
A = (9.5000, 51.0000)
B = (9.5020, 51.0000)
C = (9.5020, 51.0010)
D = (9.5030, 51.0010)


def dbf(fields, rows):
    """fields: (name, type, length, decimals); rows: tuples of values or None."""
    header_len = 32 + 32 * len(fields) + 1
    record_len = 1 + sum(f[2] for f in fields)
    out = io.BytesIO()
    out.write(struct.pack("<BBBBIHH20x", 3, 126, 12, 11, len(rows), header_len, record_len))
    for name, kind, length, decimals in fields:
        out.write(struct.pack("<11sc4xBB14x", name.encode(), kind.encode(), length, decimals))
    out.write(b"\r")
    for row in rows:
        out.write(b" ")
        for (name, kind, length, decimals), value in zip(fields, row):
            if value is None:
                text = ""
            elif kind == "N" and decimals:
                text = f"{value:.{decimals}f}"
            else:
                text = str(value)
            raw = text.encode("cp1252")
            out.write(raw.rjust(length) if kind == "N" else raw.ljust(length))
    out.write(b"\x1a")
    return out.getvalue()


def shp(shape_type, geometries):
    """Returns (shp, shx). Points are (x, y); lines are lists of (x, y)."""
    records = []
    for geometry in geometries:
        if shape_type in (1, 11):
            x, y = geometry
            content = struct.pack("<idd", shape_type, x, y)
            if shape_type == 11:
                content += struct.pack("<dd", 0.0, 0.0)
        else:
            xs = [p[0] for p in geometry]
            ys = [p[1] for p in geometry]
            content = struct.pack("<i4dii", shape_type, min(xs), min(ys), max(xs), max(ys), 1, len(geometry))
            content += struct.pack("<i", 0)
            for p in geometry:
                content += struct.pack("<dd", *p)
        records.append(content)
    coords = [g if shape_type in (1, 11) else p for g in geometries for p in ([g] if shape_type in (1, 11) else g)]
    box = (min(c[0] for c in coords), min(c[1] for c in coords), max(c[0] for c in coords), max(c[1] for c in coords))

    def header(length_words):
        return struct.pack(">i5ii", 9994, 0, 0, 0, 0, 0, length_words) + struct.pack("<ii4d4d", 1000, shape_type, *box, 0, 0, 0, 0)

    body = b""
    index = b""
    offset = 50
    for n, content in enumerate(records, 1):
        body += struct.pack(">ii", n, len(content) // 2) + content
        index += struct.pack(">ii", offset, len(content) // 2)
        offset += 4 + len(content) // 2
    return header(50 + len(body) // 2) + body, header(50 + len(index) // 2) + index


def area_fields(tender):
    fields = [
        ("uuid", "C", 10, 0), ("stra_name", "C", 50, 0), ("nr", "N", 10, 0), ("nr_zusatz", "C", 10, 0),
        ("plz", "C", 10 if tender else 50, 0), ("ortsname", "C", 50, 0), ("untervers", "N", 10, 0),
        ("unterv_com", "C", 80, 0), ("soes_kkh", "N", 10, 0), ("soes_schul", "N", 10, 0), ("soes_unt", "N", 10, 0),
        ("gew_gebiet", "N", 10, 0), ("soes_lw", "N", 10, 0), ("soes_sonst", "N", 10, 0), ("soes_com", "C", 80, 0),
        ("x", "N", 9, 6), ("y", "N", 9, 6), ("mev200sist", "N", 10, 0), ("mev200spla", "N", 10, 0),
        ("mev500ist", "N", 10, 0), ("mev500plan", "N", 10, 0), ("mevgig_ist", "N", 10, 0), ("mevgig_pla", "N", 10, 0),
        ("ist_tech", "N", 10, 0), ("tech_1jahr", "N", 10, 0), ("tech_3jahr", "N", 10, 0),
    ]
    if not tender:
        fields += [("ist_hfc", "N", 10, 0), ("ist_ftth_b", "N", 10, 0)]
    fields += [("plan_ausb", "N", 10, 0), ("mev_wider", "N", 10, 0)]
    if tender:
        fields += [("ausb_firma", "C", 50, 0)]
    return fields


def area_rows(tender):
    rows = []
    for uuid, nr, suffix in (("a1", 3, None), ("a2", 5, "a")):
        row = [uuid, "Lindenweg", nr, suffix, "99999", "Musterdorf", 1, None, 0, 0, 0, 0, 0, 0, None, None, None]
        row += [0, 0, 0, 0, 0, 0, 8, 8, 8]
        if not tender:
            row += [0, 0]
        row += [None, 0]
        if tender:
            row += ["Beispielnetz GmbH"]
        rows.append(tuple(row))
    return rows


def line_length(a, b):
    # Close enough for invented lengths: the checks allow 1 % and a metre.
    from math import cos, radians, hypot

    return hypot((b[0] - a[0]) * 111_320 * cos(radians(a[1])), (b[1] - a[1]) * 111_250)


LAYERS = {
    "3.1.1 Projektgebiet nach Markterkundungsverfahren": (1, area_fields(False), [C, D], area_rows(False)),
    "3.1.2 Projektgebiet nach Vergabeverfahren": (1, area_fields(True), [C, D], area_rows(True)),
    "3.2.1.1 Bauten und Netztechnik": (
        1,
        [("art", "N", 10, 0), ("kollokatio", "N", 10, 0), ("art_sonst", "C", 50, 0), ("zustand", "N", 10, 0),
         ("bezeichner", "C", 50, 0), ("id", "N", 10, 0), ("id_tech", "N", 10, 0)],
        [A, A, B, B, C, D],
        [(12, 0, None, 1, "PoP_001", 1, -1), (30, 0, None, 1, "Geh_001", 2, -1), (30, 0, None, 1, "KVz_001", 3, -1),
         (14, 0, None, 1, "GfVt_001", 4, 1), (16, 0, None, 1, "HUEP_001", 5, 4), (16, 0, None, 1, "HUEP_002", 6, 4)],
    ),
    "3.2.1.2 Endverbraucher": (11, [("endkunde", "N", 10, 0), ("id_netze", "N", 10, 0)], [C, D], [(1, 5), (2, 6)]),
    "3.2.2.1 Trassenbau": (
        3,
        [("id", "N", 10, 0), ("trassenb", "N", 10, 0), ("mitverleg", "N", 10, 0)],
        [[A, B], [B, C], [C, D]],
        [(1, 11, 0), (2, 12, 0), (3, 12, 0)],
    ),
    "3.2.2.2 Leerrohre": (
        3,
        [("id", "N", 10, 0), ("lr_art", "N", 10, 0), ("lr_sonst", "C", 50, 0), ("lr_anzahl", "N", 10, 0),
         ("anzahl", "N", 10, 0), ("lr_reserv", "N", 10, 0), ("lae_lr", "N", 11, 2), ("zustand", "N", 10, 0)],
        [[A, B], [B, C], [C, D]],
        [(1, 11, None, 12, 1, 4, round(line_length(A, B) + 5, 2), 2),
         (2, 5, None, None, 1, None, round(line_length(B, C) + 5, 2), 2),
         (3, 5, None, None, 1, None, round(line_length(C, D) + 5, 2), 2)],
    ),
    "3.2.2.3 Verbindungen": (
        3,
        [("id", "N", 10, 0), ("verb_art", "N", 10, 0), ("v_a_sonst", "C", 50, 0), ("lae_kabel", "N", 11, 2),
         ("anzahl_f_a", "N", 10, 0), ("f_a_reserv", "N", 10, 0), ("zustand", "N", 10, 0)],
        [[A, B], [B, C], [C, D]],
        [(1, 11, None, round(line_length(A, B) + 10, 2), 144, 48, 1),
         (2, 5, None, round(line_length(B, C) + 10, 2), 6, 2, 1),
         (3, 5, None, round(line_length(C, D) + 10, 2), 6, 2, 1)],
    ),
}


def files(names=LAYERS, layers=LAYERS):
    for name in names:
        shape_type, fields, geometries, rows = layers[name]
        main, index = shp(shape_type, geometries)
        yield f"{name}.shp", main
        yield f"{name}.shx", index
        yield f"{name}.dbf", dbf(fields, rows)
        yield f"{name}.prj", PRJ.encode()


def write_zip(path, entries):
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as z:
        for name, data in entries:
            info = zipfile.ZipInfo(name, date_time=(2026, 12, 11, 0, 0, 0))
            info.compress_type = zipfile.ZIP_DEFLATED
            z.writestr(info, data)


def geojson():
    _, fields, geometries, rows = LAYERS["3.2.2.3 Verbindungen"]
    names = [f[0] for f in fields]
    return {
        "type": "FeatureCollection",
        "crs": {"type": "name", "properties": {"name": "urn:ogc:def:crs:EPSG::4258"}},
        "features": [
            {
                "type": "Feature",
                "properties": dict(zip(names, row)),
                "geometry": {"type": "LineString", "coordinates": [list(p) for p in line]},
            }
            for line, row in zip(geometries, rows)
        ],
    }


def feature_collection(rows, geometry=None):
    """rows: dicts of properties; geometry: a function of the row index, or None for a table."""
    return {
        "type": "FeatureCollection",
        "features": [
            {"type": "Feature", "properties": row, "geometry": geometry(i) if geometry else None}
            for i, row in enumerate(rows)
        ],
    }


def point(c):
    return {"type": "Point", "coordinates": list(c)}


def line(*cs):
    return {"type": "LineString", "coordinates": [list(c) for c in cs]}


def plan_6_0():
    """The 5.1 network as edition 6.0 asks for it. RFC 7946: no crs member, WGS84."""
    lines = [(A, B), (B, C), (C, D)]
    area = [
        {"uuid": "a1", "stra_name": "Lindenweg", "nr": 3, "nr_zusatz": None, "plz": "99999", "ortsname": "Musterdorf",
         "untervers": 1, "ausb_firma": "Beispielnetz GmbH"},
        {"uuid": "a2", "stra_name": "Lindenweg", "nr": 5, "nr_zusatz": "a", "plz": "99999", "ortsname": "Musterdorf",
         "untervers": 1, "ausb_firma": "Beispielnetz GmbH"},
    ]
    sites = [A, B, B, C, D]
    facilities = [
        {"b_n_id": f"BN-{i + 1}", "art": art, "kollokatio": 0, "art_sonst": None, "zustand": 1, "lagegenau": 2,
         "zug_punkt": 0, "resi_rel": 0, "bezeichner": name, "uuid": uuid}
        for i, (art, name, uuid) in enumerate(
            [(12, "PoP_001", None), (30, "KVz_001", None), (14, "GfVt_001", None), (16, "HUEP_001", "a1"),
             (16, "HUEP_002", "a2")]
        )
    ]
    links = [{"bn_id_auf": up, "bn_id_an": down} for up, down in (("BN-1", "BN-3"), ("BN-3", "BN-4"), ("BN-3", "BN-5"))]
    resilient = [{"b_n_id": "BN-1", "zugangspunkt": 0, "resi_art": 1, "resi_sonst": None, "ers_strom": 1,
                  "temp_uebg": 0, "wh_punkt": 0, "phy_schutz": 1}]
    users = [
        {"endv_id": "E-1", "b_n_id": "BN-4", "status": 3, "endkunde": 1, "uuid": "a1", "lr_id": "LR-2"},
        {"endv_id": "E-2", "b_n_id": "BN-5", "status": 3, "endkunde": 2, "uuid": "a2", "lr_id": "LR-3"},
    ]
    trenches = [
        {"abschn_id": f"T-{i + 1}", "trassenb": 11 if i == 0 else 12, "verfahren": 1, "verf_sonst": None,
         "mitverleg": 0, "mitver_art": None}
        for i in range(3)
    ]
    ducts = [
        {"lr_id": "LR-1", "lr_art": 11, "lr_sonst": None, "lr_anzahl": 12, "anzahl": 1, "lr_reserv": 4, "zustand": 2,
         "b_n_id": "BN-1"},
        {"lr_id": "LR-2", "lr_art": 5, "lr_sonst": None, "lr_anzahl": None, "anzahl": 1, "lr_reserv": None,
         "zustand": 2, "b_n_id": "BN-3"},
        {"lr_id": "LR-3", "lr_art": 5, "lr_sonst": None, "lr_anzahl": None, "anzahl": 1, "lr_reserv": None,
         "zustand": 2, "b_n_id": "BN-4"},
    ]
    connections = [
        {"verb_id": f"V-{i + 1}", "verb_art": art, "v_a_sonst": None,
         "lae_kabel": round(line_length(*lines[i]) + 10, 2), "anzahl_f_a": fibres, "f_a_reserv": spare, "zustand": 1}
        for i, (art, fibres, spare) in enumerate([(11, 144, 48), (5, 6, 2), (5, 6, 2)])
    ]
    shared = [{"mitv_id": "M-1", "abschn_id": "T-2", "lr_art_mit": 5, "lr_sonst_m": None, "lr_anz_mit": None,
               "lae_mit": round(line_length(B, C) + 5, 2), "e_fname": "Stadtwerke Musterdorf"}]
    resilience = [{"b_n_id": "BN-1", "endv_id": "E-1", "redund_ver": 1, "redund_typ": 1, "anzahl_f_a": 12}]
    on_line = lambda i: line(*lines[i])  # noqa: E731
    layers = {
        "4.1 Projektgebiet nach Vergabeverfahren": feature_collection(area, lambda i: point([C, D][i])),
        "4.2 Bauten und Netztechnik": feature_collection(facilities, lambda i: point(sites[i])),
        "4.3 Hilfstabelle Bauten_Netztechnik": feature_collection(links),
        "4.4 Resiliente Bauten und Netztechnik": feature_collection(resilient, lambda i: point(A)),
        "4.5 Endverbraucher": feature_collection(users, lambda i: point([C, D][i])),
        "4.6 Trassenbau": feature_collection(trenches, on_line),
        "4.7 Hilfstabelle Trasse_Verbindung": feature_collection([]),
        "4.8 Hilfstabelle Trasse_Leerrohr": feature_collection(
            [{"abschn_id": f"T-{i + 1}", "lr_id": f"LR-{i + 1}"} for i in range(3)]),
        "4.9 Leerrohre": feature_collection(ducts, on_line),
        "4.10 Hilfstabelle Leerrohr_Leerrohr": feature_collection([]),
        "4.11 Verbindungen": feature_collection(connections, on_line),
        "4.12 Hilfstabelle Verbindung_Leerrohr": feature_collection(
            [{"verb_id": f"V-{i + 1}", "lr_id": f"LR-{i + 1}"} for i in range(3)]),
        "4.13 Mitverlegung": feature_collection(shared, lambda i: line(B, C)),
        "4.14 Resilienz": feature_collection(resilience, lambda i: line(A, B)),
    }
    return [(f"{name}.geojson", json.dumps(fc, ensure_ascii=False).encode()) for name, fc in layers.items()]


# A place off the network: a trench, a duct and a cable all end there, at no site.
E = (9.5040, 51.0010)


def loose_end():
    """The plan with one more trench, duct and connection from D to E, where nothing is."""
    layers = dict(LAYERS)
    extra = {
        "3.2.2.1 Trassenbau": (4, 12, 0),
        "3.2.2.2 Leerrohre": (4, 5, None, None, 1, None, round(line_length(D, E) + 5, 2), 2),
        "3.2.2.3 Verbindungen": (4, 5, None, round(line_length(D, E) + 10, 2), 6, 2, 1),
    }
    for name, row in extra.items():
        shape_type, fields, geometries, rows = layers[name]
        layers[name] = (shape_type, fields, geometries + [[D, E]], rows + [row])
    return files(layers=layers)


def macos():
    """The plan as QGIS writes it (a .cpg per layer) and macOS Finder packs it (__MACOSX/, .DS_Store)."""
    entries = []
    for name, data in files():
        entries.append((f"Netzplan/{name}", data))
        entries.append((f"__MACOSX/Netzplan/._{name}", b"\x00\x05\x16\x07\x00\x02\x00\x00Mac OS X"))
        if name.endswith(".dbf"):
            entries.append((f"Netzplan/{name[:-4]}.cpg", b"UTF-8"))
    entries.append(("Netzplan/.DS_Store", b"\x00\x00\x00\x01Bud1"))
    return entries


def folders():
    """The plan with Trassenbau twice: in alt/ and in neu/."""
    trench = "3.2.2.1 Trassenbau"
    rest = [(n, d) for n, d in files() if not n.startswith(trench)]
    both = [(f"{folder}/{n}", d) for folder in ("alt", "neu") for n, d in files([trench])]
    return rest + both


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    write_zip(OUT / "plan.zip", files())
    # A plan as GIS programs often export it: a code page file next to the layers, one projection file lost.
    incomplete = [(n, d) for n, d in files() if n != "3.2.2.1 Trassenbau.prj"]
    incomplete.append(("3.2.2.1 Trassenbau.cpg", b"UTF-8"))
    write_zip(OUT / "incomplete.zip", incomplete)
    write_zip(OUT / "plan-6.0.zip", plan_6_0())
    write_zip(OUT / "loose-end.zip", loose_end())
    write_zip(OUT / "macos.zip", macos())
    write_zip(OUT / "folders.zip", folders())
    (OUT / "3.2.2.3 Verbindungen.geojson").write_text(json.dumps(geojson(), indent=1, ensure_ascii=False) + "\n")


if __name__ == "__main__":
    main()
