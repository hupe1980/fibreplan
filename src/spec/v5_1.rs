//! Edition 5.1 of 3 April 2023, tables 3.1.1 to 3.2.2.4.

use super::{BUNDLES, Field, LayerKind, NO_YES, Need, P1, P4, P34, P234, explains, float, int, text};

const SOES: &[i64] = &[0, 2, 4, 6, 7, 8, 9, 100];
const TECH: &[i64] = &[1, 2, 8];
const PASSED: &[i64] = &[0, 1, 2];
const DUCT_KINDS: &[i64] = &[1, 2, 3, 4, 5, 6, 11, 12, 13, 14, 15, 16, 21, 22, 23, 24, 25, 99];

macro_rules! area {
    ($p:expr; $($extra:expr),*; $($tail:expr),*) => {
        &[
            // "Bei Adressen ohne uuid" it is assigned on submission.
            text("uuid", $p).with(Need::Optional),
            text("stra_name", $p),
            int("nr", $p, &[]),
            text("nr_zusatz", $p).with(Need::Optional),
            text("plz", $p),
            text("ortsname", $p),
            int("untervers", $p, NO_YES),
            text("unterv_com", $p).with(Need::Optional),
            int("soes_kkh", $p, NO_YES),
            int("soes_schul", $p, NO_YES),
            int("soes_unt", $p, NO_YES),
            int("gew_gebiet", $p, NO_YES),
            int("soes_lw", $p, NO_YES),
            int("soes_sonst", $p, SOES),
            text("soes_com", $p).with(explains("soes_sonst", 100)),
            // "nur notwendig falls die Dateneingabe mittels CSV erfolgt".
            float("x", $p).with(Need::CsvOnly),
            float("y", $p).with(Need::CsvOnly),
            int("mev200sist", $p, NO_YES),
            int("mev200spla", $p, NO_YES),
            int("mev500ist", $p, NO_YES),
            int("mev500plan", $p, NO_YES),
            int("mevgig_ist", $p, NO_YES),
            int("mevgig_pla", $p, NO_YES),
            int("ist_tech", $p, TECH),
            int("tech_1jahr", $p, TECH),
            int("tech_3jahr", $p, TECH),
            $($extra,)*
            // Only set while pre-marketing runs.
            int("plan_ausb", $p, &[3]).with(Need::Optional),
            int("mev_wider", $p, NO_YES),
            $($tail,)*
        ]
    };
}

const SURVEY: &[Field] = area!(P1; int("ist_hfc", P1, PASSED), int("ist_ftth_b", P1, PASSED););
const TENDER: &[Field] = area!(P234; ; text("ausb_firma", P234));

const FACILITIES: &[Field] = &[
    int("art", P234, &[11, 12, 13, 14, 15, 16, 17, 18, 19, 30, 31, 32, 99]),
    int("kollokatio", P234, NO_YES),
    text("art_sonst", P234).with(explains("art", 99)),
    int("zustand", P234, &[1, 2]),
    text("bezeichner", P34),
    int("id", P234, &[]),
    int("id_tech", P4, &[]),
];

const END_USERS: &[Field] = &[int("endkunde", P34, &[1, 2, 3, 4, 5, 6]), int("id_netze", P34, &[])];

const TRENCHES: &[Field] =
    &[int("id", P234, &[]), int("trassenb", P34, &[11, 12]), int("mitverleg", P34, NO_YES)];

const DUCTS: &[Field] = &[
    int("id", P234, &[]),
    int("lr_art", P234, DUCT_KINDS),
    text("lr_sonst", P234).with(explains("lr_art", 99)),
    int("lr_anzahl", P234, &[]).with(Need::If { field: "lr_art", values: BUNDLES }),
    int("anzahl", P234, &[]),
    int("lr_reserv", P234, &[]).with(Need::If { field: "lr_art", values: BUNDLES }),
    float("lae_lr", P234),
    int("zustand", P34, &[1, 2, 3, 4]),
];

const CONNECTIONS: &[Field] = &[
    int("id", P234, &[]),
    int("verb_art", P234, &[1, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 99]),
    text("v_a_sonst", P234).with(explains("verb_art", 99)),
    // A radio link (4) has no cable length.
    float("lae_kabel", P234).with(Need::Unless { field: "verb_art", values: &[4] }),
    int("anzahl_f_a", P34, &[]),
    int("f_a_reserv", P34, &[]),
    int("zustand", P234, &[1, 2]),
];

const SHARED: &[Field] = &[
    int("id", P234, &[]),
    int("lr_art_mit", P234, DUCT_KINDS),
    text("lr_sonst_m", P234).with(explains("lr_art_mit", 99)),
    int("lr_anz_mit", P234, &[]).with(Need::If { field: "lr_art_mit", values: BUNDLES }),
    text("e_fname", P234),
];

pub(super) fn fields(kind: LayerKind) -> &'static [Field] {
    use LayerKind::*;
    match kind {
        SurveyArea => SURVEY,
        TenderArea => TENDER,
        Facilities => FACILITIES,
        EndUsers => END_USERS,
        Trenches => TRENCHES,
        Ducts => DUCTS,
        Connections => CONNECTIONS,
        SharedLaying => SHARED,
        _ => &[],
    }
}

/// By the fields only 5.1 layers have; the two project areas, which share their fields, by name.
pub(super) fn recognise(has: &dyn Fn(&str) -> bool, name: &str) -> Option<LayerKind> {
    use LayerKind::*;
    if has("endkunde") || has("id_netze") {
        return Some(EndUsers);
    }
    if has("art") && (has("id_tech") || has("kollokatio")) {
        return Some(Facilities);
    }
    if has("trassenb") {
        return Some(Trenches);
    }
    if has("lr_art_mit") {
        return Some(SharedLaying);
    }
    if has("lr_art") {
        return Some(Ducts);
    }
    if has("verb_art") {
        return Some(Connections);
    }
    if has("mev200sist") || has("untervers") || has("stra_name") {
        if super::has_section(name, "3.1.1") || name.contains("markterkundung") {
            return Some(SurveyArea);
        }
        if super::has_section(name, "3.1.2") || name.contains("vergabe") {
            return Some(TenderArea);
        }
        if has("ausb_firma") {
            return Some(TenderArea);
        }
        if has("ist_hfc") || has("ist_ftth_b") {
            return Some(SurveyArea);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spec::Phase;

    #[test]
    fn tender_area_ends_with_the_firm() {
        assert_eq!(TENDER.len(), 29);
        assert_eq!(TENDER[27].name, "mev_wider");
        assert_eq!(TENDER[28].name, "ausb_firma");
        assert!(TENDER.iter().all(|f| f.required_in(Phase::Planning) && !f.required_in(Phase::MarketSurvey)));
        assert_eq!(SURVEY.len(), 30);
    }
}
