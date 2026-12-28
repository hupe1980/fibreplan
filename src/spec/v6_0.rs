//! Edition 6.0 of 30 November 2026, tables 4.1 to 4.14.
//!
//! The marks for phases 2 and 4 were read from the position of each × under the column headers of the PDF.

use super::{BUNDLES, Field, LayerKind, NO_YES, Need, P2, P4, P24, explains, float, int, text};

const DUCT_KINDS: &[i64] = &[2, 3, 4, 5, 6, 11, 12, 13, 14, 15, 16, 21, 22, 23, 24, 25, 99];

const TENDER: &[Field] = &[
    // "Bei Adressen ohne uuid" it is assigned on submission.
    text("uuid", P2).with(Need::Optional),
    text("stra_name", P2),
    int("nr", P2, &[]),
    text("nr_zusatz", P2).with(Need::Optional),
    text("plz", P2),
    text("ortsname", P2),
    int("untervers", P2, NO_YES),
    text("ausb_firma", P2),
];

const FACILITIES: &[Field] = &[
    text("b_n_id", P24),
    int("art", P24, &[11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 30, 31, 32, 99]),
    int("kollokatio", P24, NO_YES),
    text("art_sonst", P24).with(explains("art", 99)),
    int("zustand", P24, &[1, 2, 3]),
    int("lagegenau", P4, &[1, 2, 3, 4]),
    int("zug_punkt", P4, NO_YES),
    int("resi_rel", P4, NO_YES),
    text("bezeichner", P24),
    // "zu befüllen bei Adressbezug": a HÜP/ApL.
    text("uuid", P24).with(Need::If { field: "art", values: &[16] }),
];

const FACILITY_LINKS: &[Field] = &[text("bn_id_auf", P4), text("bn_id_an", P4)];

const RESILIENT_FACILITIES: &[Field] = &[
    text("b_n_id", P24),
    int("zugangspunkt", P4, NO_YES),
    int("resi_art", P4, &[1, 2, 3, 4, 5, 99]),
    // The table gives no type; the explanation of "Sonstige" is text everywhere else.
    text("resi_sonst", P4).with(explains("resi_art", 99)),
    int("ers_strom", P4, NO_YES),
    int("temp_uebg", P4, NO_YES),
    int("wh_punkt", P4, NO_YES),
    int("phy_schutz", P4, NO_YES),
];

const END_USERS: &[Field] = &[
    text("endv_id", P4),
    text("b_n_id", P4),
    int("status", P4, &[1, 2, 3]),
    int("endkunde", P4, &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19]),
    text("uuid", P4),
    text("lr_id", P4),
];

const TRENCHES: &[Field] = &[
    text("abschn_id", P24),
    int("trassenb", P4, &[11, 12, 13]),
    int("verfahren", P4, &[1, 2, 3, 6, 7, 10, 99]),
    text("verf_sonst", P4).with(explains("verfahren", 99)),
    int("mitverleg", P4, NO_YES),
    int("mitver_art", P4, &[1, 2, 3, 4, 5]).with(Need::If { field: "mitverleg", values: &[1] }),
];

const TRENCH_CONNECTIONS: &[Field] = &[text("abschn_id", P4), text("verb_id", P4)];
const TRENCH_DUCTS: &[Field] = &[text("abschn_id", P4), text("lr_id", P4)];

const DUCTS: &[Field] = &[
    text("lr_id", P24),
    int("lr_art", P24, DUCT_KINDS),
    text("lr_sonst", P4).with(explains("lr_art", 99)),
    int("lr_anzahl", P24, &[]).with(Need::If { field: "lr_art", values: BUNDLES }),
    int("anzahl", P24, &[]),
    int("lr_reserv", P4, &[]).with(Need::If { field: "lr_art", values: BUNDLES }),
    int("zustand", P24, &[1, 2, 3, 4]),
    text("b_n_id", P24),
];

const DUCT_NESTING: &[Field] = &[text("lr_id_aus", P4), text("lr_id_inn", P4)];

const CONNECTIONS: &[Field] = &[
    text("verb_id", P4),
    int("verb_art", P4, &[5, 6, 7, 8, 9, 10, 11, 12, 13, 99]),
    text("v_a_sonst", P4).with(explains("verb_art", 99)),
    float("lae_kabel", P4),
    int("anzahl_f_a", P4, &[]),
    int("f_a_reserv", P4, &[]),
    int("zustand", P4, &[1, 2, 3]),
];

const CONNECTION_DUCTS: &[Field] = &[text("verb_id", P4), text("lr_id", P4)];

const SHARED: &[Field] = &[
    text("mitv_id", P4),
    // "Bei Mitverlegung ohne eigenes gefördertes Trassenbauobjekt ist null anzugeben."
    text("abschn_id", P4).with(Need::Optional),
    int("lr_art_mit", P4, DUCT_KINDS),
    text("lr_sonst_m", P4).with(explains("lr_art_mit", 99)),
    int("lr_anz_mit", P4, &[]).with(Need::If { field: "lr_art_mit", values: BUNDLES }),
    float("lae_mit", P4),
    text("e_fname", P4),
];

const RESILIENCE: &[Field] = &[
    text("b_n_id", P4),
    text("endv_id", P4),
    int("redund_ver", P4, &[1, 2]),
    int("redund_typ", P4, &[1, 2, 3]),
    int("anzahl_f_a", P4, &[]),
];

pub(super) fn fields(kind: LayerKind) -> &'static [Field] {
    use LayerKind::*;
    match kind {
        TenderArea => TENDER,
        Facilities => FACILITIES,
        FacilityLinks => FACILITY_LINKS,
        ResilientFacilities => RESILIENT_FACILITIES,
        EndUsers => END_USERS,
        Trenches => TRENCHES,
        TrenchConnections => TRENCH_CONNECTIONS,
        TrenchDucts => TRENCH_DUCTS,
        Ducts => DUCTS,
        DuctNesting => DUCT_NESTING,
        Connections => CONNECTIONS,
        ConnectionDucts => CONNECTION_DUCTS,
        SharedLaying => SHARED,
        Resilience => RESILIENCE,
        SurveyArea => &[],
    }
}

/// By the fields: the layers by a field only they have, the auxiliary tables by their pair of ids.
pub(super) fn recognise(has: &dyn Fn(&str) -> bool) -> Option<LayerKind> {
    use LayerKind::*;
    let any = |fields: &[&str]| fields.iter().any(|f| has(f));
    Some(if any(&["redund_ver", "redund_typ"]) {
        Resilience
    } else if any(&["resi_art", "ers_strom", "temp_uebg", "wh_punkt", "phy_schutz", "zugangspunkt"]) {
        ResilientFacilities
    } else if any(&["bn_id_auf", "bn_id_an"]) {
        FacilityLinks
    } else if any(&["lr_id_aus", "lr_id_inn"]) {
        DuctNesting
    } else if any(&["endkunde", "endv_id"]) {
        EndUsers
    } else if has("verb_art") {
        Connections
    } else if any(&["lr_art_mit", "mitv_id", "lae_mit"]) {
        SharedLaying
    } else if has("lr_art") {
        Ducts
    } else if any(&["trassenb", "verfahren", "mitver_art"]) {
        Trenches
    } else if has("art") && any(&["b_n_id", "kollokatio"]) {
        Facilities
    } else if has("verb_id") && has("abschn_id") {
        TrenchConnections
    } else if has("lr_id") && has("abschn_id") {
        TrenchDucts
    } else if has("verb_id") && has("lr_id") {
        ConnectionDucts
    } else if any(&["stra_name", "untervers", "ausb_firma"]) {
        TenderArea
    } else {
        return None;
    })
}
