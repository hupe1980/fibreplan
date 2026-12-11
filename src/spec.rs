//! The layers and fields of the GIS-Nebenbestimmungen, edition 5.1 of 3 April 2023.

use core::fmt;

/// The step of the funding procedure a plan is submitted for.
///
/// The tables of the GIS-Nebenbestimmungen mark for each field the steps in which it must be given.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Phase {
    /// Phase 1: after the market survey (nach Durchführung des MEV).
    MarketSurvey = 1,
    /// Phase 2: result of the tender until construction starts (Planung).
    Planning = 2,
    /// Phase 3: interim report (Zwischennachweis).
    InterimReport = 3,
    /// Phase 4: final report (Verwendungsnachweis).
    FinalReport = 4,
}

impl Phase {
    /// All four phases in order.
    pub const ALL: [Phase; 4] =
        [Phase::MarketSurvey, Phase::Planning, Phase::InterimReport, Phase::FinalReport];

    /// The phase with the number the tables use, 1 to 4.
    pub fn from_number(number: u8) -> Option<Phase> {
        Phase::ALL.get(usize::from(number).checked_sub(1)?).copied()
    }

    /// The number the tables use, 1 to 4.
    pub fn number(self) -> u8 {
        self as u8
    }

    pub(crate) fn bit(self) -> u8 {
        1 << (self as u8 - 1)
    }
}

impl fmt::Display for Phase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Phase::MarketSurvey => "nach Durchführung des MEV",
            Phase::Planning => "Planung",
            Phase::InterimReport => "Zwischennachweis",
            Phase::FinalReport => "Verwendungsnachweis",
        };
        write!(f, "Phase {} ({name})", self.number())
    }
}

/// The eight layers of edition 5.1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LayerKind {
    /// 3.1.1 Projektgebiet nach Markterkundungsverfahren: one point per address.
    SurveyArea,
    /// 3.1.2 Projektgebiet nach Vergabeverfahren: one point per address.
    TenderArea,
    /// 3.2.1.1 Bauten und Netztechnik: buildings, housings, manholes, masts and network equipment.
    Facilities,
    /// 3.2.1.2 Endverbraucher: the end users that can be connected.
    EndUsers,
    /// 3.2.2.1 Trassenbau: civil works and overhead routes.
    Trenches,
    /// 3.2.2.2 Leerrohre: ducts.
    Ducts,
    /// 3.2.2.3 Verbindungen: cables and radio links.
    Connections,
    /// 3.2.2.4 Mitverlegung: ducts laid together with someone else's works. Optional.
    SharedLaying,
}

impl LayerKind {
    /// All eight layers in the order of the GIS-Nebenbestimmungen.
    pub const ALL: [LayerKind; 8] = [
        LayerKind::SurveyArea,
        LayerKind::TenderArea,
        LayerKind::Facilities,
        LayerKind::EndUsers,
        LayerKind::Trenches,
        LayerKind::Ducts,
        LayerKind::Connections,
        LayerKind::SharedLaying,
    ];

    /// The section number, such as `3.2.2.3`.
    pub fn section(self) -> &'static str {
        match self {
            LayerKind::SurveyArea => "3.1.1",
            LayerKind::TenderArea => "3.1.2",
            LayerKind::Facilities => "3.2.1.1",
            LayerKind::EndUsers => "3.2.1.2",
            LayerKind::Trenches => "3.2.2.1",
            LayerKind::Ducts => "3.2.2.2",
            LayerKind::Connections => "3.2.2.3",
            LayerKind::SharedLaying => "3.2.2.4",
        }
    }

    /// The official name, such as `Verbindungen`.
    pub fn title(self) -> &'static str {
        match self {
            LayerKind::SurveyArea => "Projektgebiet nach Markterkundungsverfahren",
            LayerKind::TenderArea => "Projektgebiet nach Vergabeverfahren",
            LayerKind::Facilities => "Bauten und Netztechnik",
            LayerKind::EndUsers => "Endverbraucher",
            LayerKind::Trenches => "Trassenbau",
            LayerKind::Ducts => "Leerrohre",
            LayerKind::Connections => "Verbindungen",
            LayerKind::SharedLaying => "Mitverlegung",
        }
    }

    /// Whether the layer holds points (the others hold lines).
    pub fn is_point_layer(self) -> bool {
        matches!(
            self,
            LayerKind::SurveyArea | LayerKind::TenderArea | LayerKind::Facilities | LayerKind::EndUsers
        )
    }

    /// The field that identifies a feature: `uuid` for the areas, `id` for the network, none for end users.
    pub fn id_field(self) -> Option<&'static str> {
        match self {
            LayerKind::SurveyArea | LayerKind::TenderArea => Some("uuid"),
            LayerKind::EndUsers => None,
            _ => Some("id"),
        }
    }

    /// Whether the layer must be submitted in this phase.
    pub fn required_in(self, phase: Phase) -> bool {
        self != LayerKind::SharedLaying && self.fields().iter().any(|f| f.phases & phase.bit() != 0)
    }

    /// The fields of the layer as the tables list them.
    pub fn fields(self) -> &'static [Field] {
        match self {
            LayerKind::SurveyArea => SURVEY,
            LayerKind::TenderArea => TENDER,
            LayerKind::Facilities => FACILITIES,
            LayerKind::EndUsers => END_USERS,
            LayerKind::Trenches => TRENCHES,
            LayerKind::Ducts => DUCTS,
            LayerKind::Connections => CONNECTIONS,
            LayerKind::SharedLaying => SHARED,
        }
    }

    /// The field of this name, if the layer has one.
    pub fn field(self, name: &str) -> Option<&'static Field> {
        self.fields().iter().find(|f| f.name == name)
    }

    /// Recognises a layer by its fields, then by its name.
    pub fn recognise(name: &str, fields: &[String]) -> Option<LayerKind> {
        let has = |f: &str| fields.iter().any(|g| g == f);
        let name = name.to_lowercase();
        if has("endkunde") {
            return Some(LayerKind::EndUsers);
        }
        if has("art") && has("id_tech") || has("art") && has("kollokatio") {
            return Some(LayerKind::Facilities);
        }
        if has("trassenb") {
            return Some(LayerKind::Trenches);
        }
        if has("lr_art") {
            return Some(LayerKind::Ducts);
        }
        if has("verb_art") {
            return Some(LayerKind::Connections);
        }
        if has("lr_art_mit") {
            return Some(LayerKind::SharedLaying);
        }
        if has("mev200sist") || has("untervers") || has("stra_name") {
            if name.contains("3.1.1") || name.contains("markterkundung") {
                return Some(LayerKind::SurveyArea);
            }
            if name.contains("3.1.2") || name.contains("vergabe") {
                return Some(LayerKind::TenderArea);
            }
            if has("ausb_firma") {
                return Some(LayerKind::TenderArea);
            }
            if has("ist_hfc") || has("ist_ftth_b") {
                return Some(LayerKind::SurveyArea);
            }
        }
        // Fields missing or renamed: fall back to the name alone.
        LayerKind::ALL
            .into_iter()
            .find(|kind| name.contains(kind.section()) || name.contains(&kind.title().to_lowercase()))
    }
}

impl fmt::Display for LayerKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.section(), self.title())
    }
}

/// The type a field holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldType {
    /// `integer`
    Integer,
    /// `float` or `double`
    Float,
    /// `text`
    Text,
}

/// A field of a layer as the tables list it.
#[derive(Clone, Copy, Debug)]
pub struct Field {
    /// The attribute name, such as `verb_art`.
    pub name: &'static str,
    /// The type.
    pub field_type: FieldType,
    /// The allowed values of an integer field; empty when any value is allowed.
    pub allowed: &'static [i64],
    phases: u8,
    /// Filled only in some cases: a comment, the explanation of "Sonstige", the suffix of a house number.
    pub(crate) conditional: bool,
}

impl Field {
    /// Whether the field must be given in this phase.
    pub fn required_in(&self, phase: Phase) -> bool {
        self.phases & phase.bit() != 0
    }
}

const P1: u8 = 0b0001;
const P234: u8 = 0b1110;
const P34: u8 = 0b1100;
const P4: u8 = 0b1000;

const fn int(name: &'static str, phases: u8, allowed: &'static [i64]) -> Field {
    Field { name, field_type: FieldType::Integer, allowed, phases, conditional: false }
}

const fn text(name: &'static str, phases: u8) -> Field {
    Field { name, field_type: FieldType::Text, allowed: &[], phases, conditional: false }
}

const fn float(name: &'static str, phases: u8) -> Field {
    Field { name, field_type: FieldType::Float, allowed: &[], phases, conditional: false }
}

const fn conditional(field: Field) -> Field {
    Field { conditional: true, ..field }
}

const NO_YES: &[i64] = &[0, 1];
const SOES: &[i64] = &[0, 2, 4, 6, 7, 8, 9, 100];
const TECH: &[i64] = &[1, 2, 8];
const PASSED: &[i64] = &[0, 1, 2];
const DUCT_KINDS: &[i64] = &[1, 2, 3, 4, 5, 6, 11, 12, 13, 14, 15, 16, 21, 22, 23, 24, 25, 99];

macro_rules! area {
    ($p:expr; $($extra:expr),*; $($tail:expr),*) => {
        &[
            text("uuid", $p),
            text("stra_name", $p),
            int("nr", $p, &[]),
            conditional(text("nr_zusatz", $p)),
            text("plz", $p),
            text("ortsname", $p),
            int("untervers", $p, NO_YES),
            conditional(text("unterv_com", $p)),
            int("soes_kkh", $p, NO_YES),
            int("soes_schul", $p, NO_YES),
            int("soes_unt", $p, NO_YES),
            int("gew_gebiet", $p, NO_YES),
            int("soes_lw", $p, NO_YES),
            int("soes_sonst", $p, SOES),
            conditional(text("soes_com", $p)),
            // Only needed when the data come as CSV.
            conditional(float("x", $p)),
            conditional(float("y", $p)),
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
            conditional(int("plan_ausb", $p, &[3])),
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
    conditional(text("art_sonst", P234)),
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
    conditional(text("lr_sonst", P234)),
    // Only for bundles.
    conditional(int("lr_anzahl", P234, &[])),
    int("anzahl", P234, &[]),
    conditional(int("lr_reserv", P234, &[])),
    float("lae_lr", P234),
    int("zustand", P34, &[1, 2, 3, 4]),
];

const CONNECTIONS: &[Field] = &[
    int("id", P234, &[]),
    int("verb_art", P234, &[1, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 99]),
    conditional(text("v_a_sonst", P234)),
    // Not needed for radio links.
    conditional(float("lae_kabel", P234)),
    int("anzahl_f_a", P34, &[]),
    int("f_a_reserv", P34, &[]),
    int("zustand", P234, &[1, 2]),
];

const SHARED: &[Field] = &[
    int("id", P234, &[]),
    int("lr_art_mit", P234, DUCT_KINDS),
    conditional(text("lr_sonst_m", P234)),
    conditional(int("lr_anz_mit", P234, &[])),
    text("e_fname", P234),
];

/// The field that must explain the value "Sonstige", by layer: (field, value, explanation).
pub(crate) const OTHER: &[(LayerKind, &str, i64, &str)] = &[
    (LayerKind::SurveyArea, "soes_sonst", 100, "soes_com"),
    (LayerKind::TenderArea, "soes_sonst", 100, "soes_com"),
    (LayerKind::Facilities, "art", 99, "art_sonst"),
    (LayerKind::Ducts, "lr_art", 99, "lr_sonst"),
    (LayerKind::Connections, "verb_art", 99, "v_a_sonst"),
    (LayerKind::SharedLaying, "lr_art_mit", 99, "lr_sonst_m"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tender_area_ends_with_the_firm() {
        assert_eq!(TENDER.len(), 29);
        assert_eq!(TENDER[27].name, "mev_wider");
        assert_eq!(TENDER[28].name, "ausb_firma");
        assert!(TENDER.iter().all(|f| f.required_in(Phase::Planning) && !f.required_in(Phase::MarketSurvey)));
        assert_eq!(SURVEY.len(), 30);
    }

    #[test]
    fn layers_required_per_phase() {
        let required = |p| LayerKind::ALL.into_iter().filter(|k| k.required_in(p)).collect::<Vec<_>>();
        assert_eq!(required(Phase::MarketSurvey), [LayerKind::SurveyArea]);
        assert_eq!(required(Phase::Planning).len(), 5);
        assert_eq!(required(Phase::FinalReport).len(), 6);
    }
}
