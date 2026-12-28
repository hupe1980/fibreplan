"""Writes the invented test plans in tests/data: a small network that meets edition 5.1 in phase 4, the same
network for edition 6.0 (GeoJSON in WGS84, with the auxiliary tables), the address list of 5.1 phase 1 as CSV, the
5.1 plan as QGIS and OpenJUMP write it, and the delivery of the digital construction supervision (6.0 2.4) of one 40 m scan.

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
    """Returns (shp, shx). Points are (x, y); lines are lists of (x, y), or lists of such parts."""
    records = []
    for geometry in geometries:
        if shape_type in (1, 11):
            x, y = geometry
            content = struct.pack("<idd", shape_type, x, y)
            if shape_type == 11:
                content += struct.pack("<dd", 0.0, 0.0)
        else:
            parts = geometry if isinstance(geometry[0], list) else [geometry]
            points = [p for part in parts for p in part]
            xs = [p[0] for p in points]
            ys = [p[1] for p in points]
            content = struct.pack("<i4dii", shape_type, min(xs), min(ys), max(xs), max(ys), len(parts), len(points))
            for i in range(len(parts)):
                content += struct.pack("<i", sum(len(part) for part in parts[:i]))
            for p in points:
                content += struct.pack("<dd", *p)
        records.append(content)
    coords = []
    for geometry in geometries:
        if shape_type in (1, 11):
            coords.append(geometry)
        else:
            coords += [p for part in (geometry if isinstance(geometry[0], list) else [geometry]) for p in part]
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


def addresses_csv():
    """The address list of 5.1 phase 1 as a spreadsheet writes it: semicolons, decimal commas, Windows-1252."""
    fields = [f[0] for f in area_fields(False)]
    out = [";".join(fields)]
    for row, (lon, lat) in zip(area_rows(False), [C, D]):
        values = dict(zip(fields, row))
        values.update(stra_name="Lindenstraße", x=lat, y=lon)
        out.append(";".join("" if v is None else str(v).replace(".", ",") if isinstance(v, float) else str(v)
                            for v in values.values()))
    return ("\r\n".join(out) + "\r\n").encode("cp1252")


def multi(layers=LAYERS):
    """The layers with lines of two parts that meet at the middle, as an edited line is often saved."""
    out = {}
    for name, (shape_type, fields, geometries, rows) in layers.items():
        if shape_type == 3:
            geometries = [[[a, ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)], [((a[0] + b[0]) / 2, (a[1] + b[1]) / 2), b]]
                          for a, b in geometries]
        out[name] = (shape_type, fields, geometries, rows)
    return out


def qgis():
    """The 5.1 plan as QGIS 4.4 writes it: a .cpg and a .qmd per layer, points with Z, lines of several parts; from
    a scratch layer text C 254, whole numbers N 20 and numbers N 24.15."""
    layers = {}
    for name, (shape_type, fields, geometries, rows) in multi().items():
        width = {("N", True): (24, 15), ("N", False): (20, 0)}
        real = [(n, k, *width.get((k, d > 0), (254, 0))) for n, k, _, d in fields]
        layers[name] = ({1: 11}.get(shape_type, shape_type), real, geometries, rows)
    entries = list(files(layers=layers))
    for name in LAYERS:
        entries.append((f"{name}.cpg", b"UTF-8"))
        entries.append((f"{name}.qmd", b"<!DOCTYPE qgis PUBLIC 'http://mrcc.com/qgis.dtd' 'SYSTEM'>\n<qgis/>\n"))
    return entries


def openjump():
    """The 5.1 plan as OpenJUMP 2.4 writes it: text as wide as its longest value (at least 1), whole numbers N 12,
    numbers N 33.16, a .cpg that says "OEM 1252"."""
    layers = {}
    for name, (shape_type, fields, geometries, rows) in LAYERS.items():
        def width(i, kind, decimals):
            if kind == "N":
                return (33, 16) if decimals else (12, 0)
            return max([1] + [len(row[i]) for row in rows if row[i] is not None]), 0

        layers[name] = (shape_type, [(n, k, *width(i, k, d)) for i, (n, k, _, d) in enumerate(fields)], geometries,
                        rows)
    # An umlaut in a table written as Windows-1252.
    shape_type, fields, geometries, rows = layers["3.2.1.1 Bauten und Netztechnik"]
    rows = [tuple("Gehäuse" if v == "Geh_001" else v for v in row) for row in rows]
    layers["3.2.1.1 Bauten und Netztechnik"] = (shape_type, fields, geometries, rows)
    return list(files(layers=layers)) + [(f"{name}.cpg", b"OEM 1252") for name in LAYERS]


# The scan of the delivery: 40 m east along the Lindenweg, in ETRS89 / UTM 32N (invented).
SCAN_E, SCAN_N, SCAN_LEN = 535_000.0, 5_650_700.0, 40.0
SCAN_LON, SCAN_LAT = 9.4950, 51.0010


def las():
    """A LAS 1.4 header of point format 7 (GPS time, RGB): EPSG:25832, DHHN2016 (7837), an extra dimension
    Confidence. The points are left out: only the header is read."""
    keys = [(1, 1, 0, 2), (3072, 0, 1, 25832), (4096, 0, 1, 7837)]
    geokeys = b"".join(struct.pack("<4H", *k) for k in keys)
    extra = bytearray(192)
    extra[2] = 1  # unsigned char
    extra[4:14] = b"Confidence"

    def record(user, number, data):
        return struct.pack("<H16sHH32s", 0, user, number, len(data), b"fibreplan test data") + data

    vlrs = record(b"LASF_Projection", 34735, geokeys) + record(b"LASF_Spec", 4, bytes(extra))
    h = bytearray(375)
    h[0:4] = b"LASF"
    h[24:26] = bytes([1, 4])
    h[26:58] = b"fibreplan".ljust(32, b"\0")
    h[58:90] = b"invented".ljust(32, b"\0")
    struct.pack_into("<HHHIIBH", h, 90, 340, 2026, 375, 375 + len(vlrs), 2, 7, 37)
    struct.pack_into("<6d", h, 131, 0.001, 0.001, 0.001, SCAN_E, SCAN_N, 0.0)
    struct.pack_into("<6d", h, 179, SCAN_E + SCAN_LEN, SCAN_E, SCAN_N + 3.0, SCAN_N, 102.0, 100.0)
    return bytes(h) + vlrs


def trajectory():
    """5 Hz along the scan, with the columns 6.0 2.4.2 lists."""
    head = "gps_seconds,lon,lat,alt,roll,pitch,yaw,heading,positioningMode,solutionType,satellitesRover," \
           "satellitesValid,PDOP"
    rows = [head]
    for i in range(int(SCAN_LEN) + 1):
        t = 432_000.0 + i * 0.2
        rows.append(f"{t:.1f},{SCAN_E + i:.3f},{SCAN_N + 1.5:.3f},101.2,0.1,-0.4,90.0,90.0,RTK,fixed,14,12,1.3")
    return ("\n".join(rows) + "\n").encode()


def jpeg(lat=None, lon=None, when=None):
    """A JPEG of a few bytes: an EXIF with DateTimeOriginal and a GPS position where given."""
    def ifd(entries, base):
        """entries: (tag, type, count, value bytes); data that does not fit four bytes goes after the directory."""
        size = 2 + 12 * len(entries) + 4
        head, data = struct.pack("<H", len(entries)), b""
        for tag, kind, count, value in entries:
            if len(value) <= 4:
                field = value.ljust(4, b"\0")
            else:
                field = struct.pack("<I", base + size + len(data))
                data += value
            head += struct.pack("<HHI", tag, kind, count) + field
        return head + b"\0\0\0\0" + data

    def rationals(v):
        s = round(v * 360_000)
        return struct.pack("<6I", s // 360_000, 1, s // 6000 % 60, 1, s % 6000, 100)

    exif_at = 8 + 2 + 12 * 2 + 4
    exif = ifd([(0x9003, 2, 20, when.encode() + b"\0")] if when else [], exif_at)
    gps_at = exif_at + len(exif)
    gps = ifd([(1, 2, 2, b"N\0"), (2, 5, 3, rationals(lat)), (3, 2, 2, b"E\0"), (4, 5, 3, rationals(lon))]
              if lat is not None else [], gps_at)
    tiff = b"II*\0" + struct.pack("<I", 8)
    tiff += ifd([(0x8769, 4, 1, struct.pack("<I", exif_at)), (0x8825, 4, 1, struct.pack("<I", gps_at))], 8)
    tiff += exif + gps
    app1 = b"Exif\0\0" + tiff
    return b"\xff\xd8\xff\xe1" + struct.pack(">H", len(app1) + 2) + app1 + b"\xff\xda\0\x02\xff\xd9"


def delivery():
    """The dBÜ delivery of one scan (6.0 2.4.1): point cloud, trajectory, mesh with material and texture, photos,
    vector data."""
    files = {
        "scan.las": las(),
        "trajectory.csv": trajectory(),
        "scan.obj": b"mtllib scan.mtl\nv 0 0 0\nv 40 0 0\nv 40 3 0\nusemtl ground\nf 1 2 3\n",
        "scan.mtl": b"newmtl ground\nKd 1 1 1\nmap_Kd scan.jpg\n",
        "scan.jpg": jpeg(),
    }
    # One photo every two metres, as 2.4.2 asks.
    for i in range(20):
        lon = SCAN_LON + i * 2 / (111_320 * 0.6293)
        files[f"photo-{i + 1:02}.jpg"] = jpeg(SCAN_LAT, lon, f"2026:12:11 10:00:{i * 2:02}")
    vector = feature_collection(
        [{"e_akte": "EA-0001", "scan_id": "SCAN-1", "zeitstempel": "2026-12-11T10:00:00Z", "bauverfahren": 1,
          "lagegenauigkeit": 0.05}],
        lambda i: point((SCAN_LON, SCAN_LAT)),
    )
    files["vector.geojson"] = (json.dumps(vector, indent=1) + "\n").encode()
    return files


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
    (OUT / "addresses.csv").write_bytes(addresses_csv())
    write_zip(OUT / "qgis.zip", qgis())
    write_zip(OUT / "openjump.zip", openjump())
    (OUT / "delivery").mkdir(exist_ok=True)
    for name, data in delivery().items():
        (OUT / "delivery" / name).write_bytes(data)
    (OUT / "3.2.2.3 Verbindungen.geojson").write_text(json.dumps(geojson(), indent=1, ensure_ascii=False) + "\n")


if __name__ == "__main__":
    main()
