//! The editions of the GIS-Nebenbestimmungen: their phases, layers and fields, as their tables list them.

use core::fmt;
use core::str::FromStr;

use crate::plan::Layer;

mod v5_1;
mod v6_0;

/// An edition of the GIS-Nebenbestimmungen.
///
/// The funding decision names the edition a project follows; there is no default.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Edition {
    /// Version 5.1 of 3 April 2023: Shapefile or GeoJSON in ETRS89, four phases.
    V5_1,
    /// Version 6.0 of 30 November 2026: GeoJSON in WGS84, plans in phases 2 and 4, auxiliary tables for the
    /// relations.
    V6_0,
}

impl Edition {
    /// Both editions, oldest first.
    pub const ALL: [Edition; 2] = [Edition::V5_1, Edition::V6_0];

    /// The date of the edition, as it states it.
    pub fn date(self) -> &'static str {
        match self {
            Edition::V5_1 => "03.04.2023",
            Edition::V6_0 => "30.11.2026",
        }
    }

    /// The largest submission allowed without agreement, in bytes: 200 MByte for 5.1 (1.2), 250 MByte for 6.0 (2.2).
    pub fn max_size(self) -> usize {
        match self {
            Edition::V5_1 => 200 << 20,
            Edition::V6_0 => 250 << 20,
        }
    }

    /// The layers of the edition, in the order of its tables.
    pub fn kinds(self) -> &'static [LayerKind] {
        use LayerKind::*;
        match self {
            Edition::V5_1 => {
                &[SurveyArea, TenderArea, Facilities, EndUsers, Trenches, Ducts, Connections, SharedLaying]
            }
            Edition::V6_0 => &[
                TenderArea,
                Facilities,
                FacilityLinks,
                ResilientFacilities,
                EndUsers,
                Trenches,
                TrenchConnections,
                TrenchDucts,
                Ducts,
                DuctNesting,
                Connections,
                ConnectionDucts,
                SharedLaying,
                Resilience,
            ],
        }
    }

    /// Whether a network plan is submitted in this phase. In 6.0 phase 1 is entered on the online platform (2.3.1)
    /// and phase 3 is documented by the digital construction supervision (2.3.3).
    pub fn has_plan(self, phase: Phase) -> bool {
        self == Edition::V5_1 || matches!(phase, Phase::Planning | Phase::FinalReport)
    }

    /// The other edition.
    pub(crate) fn other(self) -> Edition {
        match self {
            Edition::V5_1 => Edition::V6_0,
            Edition::V6_0 => Edition::V5_1,
        }
    }
}

impl fmt::Display for Edition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Edition::V5_1 => "5.1",
            Edition::V6_0 => "6.0",
        })
    }
}

impl FromStr for Edition {
    type Err = String;
    /// `5.1` or `6.0`; `5` and `6` as well.
    fn from_str(s: &str) -> Result<Edition, String> {
        match s.trim() {
            "5.1" | "5" | "51" => Ok(Edition::V5_1),
            "6.0" | "6" | "60" => Ok(Edition::V6_0),
            other => Err(format!("unknown edition {other:?}: 5.1 or 6.0")),
        }
    }
}

/// The step of the funding procedure a plan is submitted for.
///
/// The tables of the GIS-Nebenbestimmungen mark for each field the steps in which it must be given.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Phase {
    /// Phase 1: market survey (Markterkundungsverfahren).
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

    /// The name, such as `Verwendungsnachweis`.
    pub fn name(self) -> &'static str {
        match self {
            Phase::MarketSurvey => "Markterkundung",
            Phase::Planning => "Planung",
            Phase::InterimReport => "Zwischennachweis",
            Phase::FinalReport => "Verwendungsnachweis",
        }
    }

    pub(crate) fn bit(self) -> u8 {
        1 << (self as u8 - 1)
    }
}

impl fmt::Display for Phase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Phase {} ({})", self.number(), self.name())
    }
}

/// What a layer holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// One point per feature.
    Point,
    /// One line per feature.
    Line,
    /// No geometry: an auxiliary table of relations (6.0).
    Table,
}

/// The layers of the GIS-Nebenbestimmungen. Which belong to an edition: [`Edition::kinds`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LayerKind {
    /// Projektgebiet nach Markterkundungsverfahren (5.1 3.1.1): one point per address.
    SurveyArea,
    /// Projektgebiet nach Vergabeverfahren (5.1 3.1.2, 6.0 4.1): one point per address.
    TenderArea,
    /// Bauten und Netztechnik (5.1 3.2.1.1, 6.0 4.2): buildings, housings, manholes, masts, network equipment.
    Facilities,
    /// Hilfstabelle Bauten_Netztechnik (6.0 4.3): which equipment feeds which.
    FacilityLinks,
    /// Resiliente Bauten und Netztechnik (6.0 4.4). Optional.
    ResilientFacilities,
    /// Endverbraucher (5.1 3.2.1.2, 6.0 4.5): the end users that can be connected.
    EndUsers,
    /// Trassenbau (5.1 3.2.2.1, 6.0 4.6): civil works and overhead routes.
    Trenches,
    /// Hilfstabelle Trasse_Verbindung (6.0 4.7): cables laid directly in a trench.
    TrenchConnections,
    /// Hilfstabelle Trasse_Leerrohr (6.0 4.8): ducts in a trench.
    TrenchDucts,
    /// Leerrohre (5.1 3.2.2.2, 6.0 4.9): ducts.
    Ducts,
    /// Hilfstabelle Leerrohr_Leerrohr (6.0 4.10): ducts inside ducts.
    DuctNesting,
    /// Verbindungen (5.1 3.2.2.3, 6.0 4.11): cables and, in 5.1, radio links.
    Connections,
    /// Hilfstabelle Verbindung_Leerrohr (6.0 4.12): cables in ducts.
    ConnectionDucts,
    /// Mitverlegung (5.1 3.2.2.4, 6.0 4.13): ducts laid together with other works. Optional.
    SharedLaying,
    /// Resilienz (6.0 4.14): redundant routes. Optional.
    Resilience,
}

impl LayerKind {
    /// The section of an edition that lists the layer, such as `3.2.2.3` or `4.11`; `None` when the edition has no
    /// such layer.
    pub fn section(self, edition: Edition) -> Option<&'static str> {
        use LayerKind::*;
        match edition {
            Edition::V5_1 => Some(match self {
                SurveyArea => "3.1.1",
                TenderArea => "3.1.2",
                Facilities => "3.2.1.1",
                EndUsers => "3.2.1.2",
                Trenches => "3.2.2.1",
                Ducts => "3.2.2.2",
                Connections => "3.2.2.3",
                SharedLaying => "3.2.2.4",
                _ => return None,
            }),
            Edition::V6_0 => Some(match self {
                TenderArea => "4.1",
                Facilities => "4.2",
                FacilityLinks => "4.3",
                ResilientFacilities => "4.4",
                EndUsers => "4.5",
                Trenches => "4.6",
                TrenchConnections => "4.7",
                TrenchDucts => "4.8",
                Ducts => "4.9",
                DuctNesting => "4.10",
                Connections => "4.11",
                ConnectionDucts => "4.12",
                SharedLaying => "4.13",
                Resilience => "4.14",
                SurveyArea => return None,
            }),
        }
    }

    /// The official name, such as `Verbindungen` or `Hilfstabelle Trasse_Leerrohr`.
    pub fn title(self) -> &'static str {
        use LayerKind::*;
        match self {
            SurveyArea => "Projektgebiet nach Markterkundungsverfahren",
            TenderArea => "Projektgebiet nach Vergabeverfahren",
            Facilities => "Bauten und Netztechnik",
            FacilityLinks => "Hilfstabelle Bauten_Netztechnik",
            ResilientFacilities => "Resiliente Bauten und Netztechnik",
            EndUsers => "Endverbraucher",
            Trenches => "Trassenbau",
            TrenchConnections => "Hilfstabelle Trasse_Verbindung",
            TrenchDucts => "Hilfstabelle Trasse_Leerrohr",
            Ducts => "Leerrohre",
            DuctNesting => "Hilfstabelle Leerrohr_Leerrohr",
            Connections => "Verbindungen",
            ConnectionDucts => "Hilfstabelle Verbindung_Leerrohr",
            SharedLaying => "Mitverlegung",
            Resilience => "Resilienz",
        }
    }

    /// What the layer holds: points, lines, or a table without geometry.
    pub fn shape(self) -> Shape {
        use LayerKind::*;
        match self {
            SurveyArea | TenderArea | Facilities | ResilientFacilities | EndUsers => Shape::Point,
            Trenches | Ducts | Connections | SharedLaying | Resilience => Shape::Line,
            FacilityLinks | TrenchConnections | TrenchDucts | DuctNesting | ConnectionDucts => Shape::Table,
        }
    }

    /// The field that identifies a feature, if the layer has one in the edition.
    pub fn id_field(self, edition: Edition) -> Option<&'static str> {
        use LayerKind::*;
        match (edition, self) {
            (_, SurveyArea | TenderArea) => Some("uuid"),
            (Edition::V5_1, Facilities | Trenches | Ducts | Connections | SharedLaying) => Some("id"),
            (Edition::V6_0, Facilities) => Some("b_n_id"),
            (Edition::V6_0, EndUsers) => Some("endv_id"),
            (Edition::V6_0, Trenches) => Some("abschn_id"),
            (Edition::V6_0, Ducts) => Some("lr_id"),
            (Edition::V6_0, Connections) => Some("verb_id"),
            (Edition::V6_0, SharedLaying) => Some("mitv_id"),
            _ => None,
        }
    }

    /// Whether the layer is submitted only when it applies: Mitverlegung, and in 6.0 the resilience layers.
    pub fn is_optional(self) -> bool {
        matches!(self, LayerKind::SharedLaying | LayerKind::ResilientFacilities | LayerKind::Resilience)
    }

    /// Whether the layer must be submitted in this phase of the edition.
    pub fn required_in(self, edition: Edition, phase: Phase) -> bool {
        !self.is_optional() && self.fields(edition).iter().any(|f| f.required_in(phase))
    }

    /// The fields of the layer as the edition's table lists them; none when the edition has no such layer.
    pub fn fields(self, edition: Edition) -> &'static [Field] {
        match edition {
            Edition::V5_1 => v5_1::fields(self),
            Edition::V6_0 => v6_0::fields(self),
        }
    }

    /// The field of this name, if the layer has one in the edition.
    pub fn field(self, edition: Edition, name: &str) -> Option<&'static Field> {
        self.fields(edition).iter().find(|f| f.name == name)
    }

    /// The layer a file name stands for, such as `3.2.2.1 Trassenbau.dbf`, for a file that could not be read.
    pub(crate) fn named(edition: Edition, file: &str) -> Option<LayerKind> {
        by_name(edition, &normalise(file))
    }

    /// Recognises a layer in an edition by its fields, then by its name.
    ///
    /// A layer with a field only the other edition has is not recognised: a plan for 5.1 checked as 6.0 is named as
    /// such rather than half matched. A 6.0 layer recognised by its own fields may carry an `id` as well: QGIS adds
    /// one, and plans moved from 5.1 keep it.
    pub fn recognise(edition: Edition, layer: &Layer) -> Option<LayerKind> {
        let has = |f: &str| layer.has(f);
        let (other_only, generic): (&[&str], &[&str]) = match edition {
            Edition::V5_1 => (
                &["b_n_id", "lr_id", "verb_id", "abschn_id", "endv_id", "mitv_id", "bn_id_auf", "lr_id_aus"],
                &[],
            ),
            Edition::V6_0 => (&["id_tech", "id_netze", "lae_lr"], &["id"]),
        };
        if other_only.iter().any(|f| has(f)) {
            return None;
        }
        let by_fields = match edition {
            Edition::V5_1 => v5_1::recognise(&has, &normalise(&layer.name)),
            Edition::V6_0 => v6_0::recognise(&has),
        };
        let generic = generic.iter().any(|f| has(f));
        match by_fields {
            // With an `id` as well, only a layer that has its own id field is this edition's.
            Some(kind) if generic => kind.id_field(edition).is_none_or(has).then_some(kind),
            Some(kind) => Some(kind),
            None if generic => None,
            None => by_name(edition, &normalise(&layer.name)),
        }
    }
}

impl fmt::Display for LayerKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.title())
    }
}

/// A file name in lower case, with `_` and `-` as blanks.
fn normalise(name: &str) -> String {
    name.to_lowercase().replace(['_', '-'], " ")
}

/// Whether a name contains a section number on its own: `4.1` in `4.1 Projektgebiet`, not in `4.10 …`.
fn has_section(name: &str, section: &str) -> bool {
    let bounded = |c: Option<char>| !c.is_some_and(|c| c.is_ascii_digit() || c == '.');
    name.match_indices(section).any(|(i, _)| {
        bounded(name[..i].chars().next_back()) && bounded(name[i + section.len()..].chars().next())
    })
}

fn by_name(edition: Edition, name: &str) -> Option<LayerKind> {
    use LayerKind::*;
    if let Some(&kind) =
        edition.kinds().iter().find(|k| k.section(edition).is_some_and(|s| has_section(name, s)))
    {
        return Some(kind);
    }
    // Most specific first: `Trasse_Verbindung` before `Verbindungen`.
    const NAMES: &[(&str, LayerKind)] = &[
        ("markterkundung", SurveyArea),
        ("vergabe", TenderArea),
        ("resiliente bauten", ResilientFacilities),
        ("bauten netztechnik", FacilityLinks),
        ("bauten und netztechnik", Facilities),
        ("endverbraucher", EndUsers),
        ("trasse verbindung", TrenchConnections),
        ("trasse leerrohr", TrenchDucts),
        ("leerrohr leerrohr", DuctNesting),
        ("verbindung leerrohr", ConnectionDucts),
        ("trassenbau", Trenches),
        ("leerrohre", Ducts),
        ("verbindungen", Connections),
        ("mitverlegung", SharedLaying),
        ("resilienz", Resilience),
    ];
    NAMES.iter().find(|(n, k)| name.contains(n) && edition.kinds().contains(k)).map(|&(_, k)| k)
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

/// When a field must hold a value, beyond the phases its table marks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Need {
    /// Always, in the phases marked.
    Always,
    /// May be empty: a house number suffix, a comment.
    Optional,
    /// Only when the data come as CSV, which a plan file never is (5.1: `x`, `y`).
    CsvOnly,
    /// The explanation of "Sonstige": must be given when `field` holds `value`, in any phase.
    Explains {
        /// The field whose value needs explaining.
        field: &'static str,
        /// The value "Sonstige".
        value: i64,
    },
    /// Must be given when `field` holds one of `values`, such as `uuid` of a HÜP/ApL.
    If {
        /// The field the condition reads.
        field: &'static str,
        /// The values that require this field.
        values: &'static [i64],
    },
    /// Must be given unless `field` holds one of `values`, such as `lae_kabel` of a radio link.
    Unless {
        /// The field the condition reads.
        field: &'static str,
        /// The values that exempt this field.
        values: &'static [i64],
    },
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
    /// When the field must hold a value.
    pub need: Need,
    phases: u8,
}

impl Field {
    /// Whether the table marks the field for this phase.
    pub fn required_in(&self, phase: Phase) -> bool {
        self.phases & phase.bit() != 0
    }

    /// Whether the field counts or measures something, so a value below zero makes no sense.
    pub(crate) fn is_quantity(&self) -> bool {
        const COUNTS: [&str; 6] =
            ["anzahl", "lr_anzahl", "lr_reserv", "lr_anz_mit", "anzahl_f_a", "f_a_reserv"];
        COUNTS.contains(&self.name) || self.name.starts_with("lae_")
    }

    const fn with(self, need: Need) -> Field {
        Field { need, ..self }
    }
}

const P1: u8 = 0b0001;
const P2: u8 = 0b0010;
const P4: u8 = 0b1000;
const P24: u8 = 0b1010;
const P34: u8 = 0b1100;
const P234: u8 = 0b1110;

const fn int(name: &'static str, phases: u8, allowed: &'static [i64]) -> Field {
    Field { name, field_type: FieldType::Integer, allowed, need: Need::Always, phases }
}

const fn text(name: &'static str, phases: u8) -> Field {
    Field { name, field_type: FieldType::Text, allowed: &[], need: Need::Always, phases }
}

const fn float(name: &'static str, phases: u8) -> Field {
    Field { name, field_type: FieldType::Float, allowed: &[], need: Need::Always, phases }
}

const fn explains(field: &'static str, value: i64) -> Need {
    Need::Explains { field, value }
}

const NO_YES: &[i64] = &[0, 1];
/// The `lr_art` values of a bundle (Rohrverband) and of MR4: they need `lr_anzahl`.
const BUNDLES: &[i64] = &[11, 12, 13, 14, 15, 16, 21];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::{Crs, Format};

    fn layer(name: &str, fields: &[&str]) -> Layer {
        let fields: Vec<String> = fields.iter().map(|f| f.to_string()).collect();
        Layer::new(name, Format::GeoJson, Crs::Unstated, fields, Vec::new())
    }

    #[test]
    fn layers_required_per_phase() {
        let required = |e: Edition, p| e.kinds().iter().filter(|k| k.required_in(e, p)).count();
        assert_eq!(required(Edition::V5_1, Phase::MarketSurvey), 1);
        assert_eq!(required(Edition::V5_1, Phase::Planning), 5);
        assert_eq!(required(Edition::V5_1, Phase::FinalReport), 6);
        // 4.1 in phase 2 only; the auxiliary tables, end users and connections in phase 4 only.
        assert_eq!(required(Edition::V6_0, Phase::Planning), 4);
        assert_eq!(required(Edition::V6_0, Phase::FinalReport), 10);
    }

    #[test]
    fn sections_and_names() {
        assert!(has_section("4.1 projektgebiet", "4.1"));
        assert!(!has_section("4.10 leerrohr", "4.1"));
        assert!(!has_section("14.1", "4.1"));
        let v6 = Edition::V6_0;
        assert_eq!(layer("Trasse_Verbindung", &[]).kind(v6), Some(LayerKind::TrenchConnections));
        assert_eq!(layer("4.10", &[]).kind(v6), Some(LayerKind::DuctNesting));
        assert_eq!(layer("Bauten_Netztechnik", &[]).kind(v6), Some(LayerKind::FacilityLinks));
        assert_eq!(layer("Bauten und Netztechnik", &[]).kind(v6), Some(LayerKind::Facilities));
        assert_eq!(layer("Trasse_Verbindung", &[]).kind(Edition::V5_1), None);
    }

    #[test]
    fn each_edition_keeps_to_its_fields() {
        let ducts_6 = layer("export", &["lr_id", "lr_art", "anzahl"]);
        assert_eq!(ducts_6.kind(Edition::V6_0), Some(LayerKind::Ducts));
        assert_eq!(ducts_6.kind(Edition::V5_1), None);
        let ducts_5 = layer("Leerrohre", &["id", "lr_art", "lae_lr"]);
        assert_eq!(ducts_5.kind(Edition::V5_1), Some(LayerKind::Ducts));
        assert_eq!(ducts_5.kind(Edition::V6_0), None);
        let links = layer("x", &["verb_id", "lr_id"]);
        assert_eq!(links.kind(Edition::V6_0), Some(LayerKind::ConnectionDucts));
    }

    #[test]
    fn editions_parse() {
        assert_eq!("6".parse(), Ok(Edition::V6_0));
        assert_eq!("5.1".parse(), Ok(Edition::V5_1));
        assert!("5.0".parse::<Edition>().is_err());
        assert!(!Edition::V6_0.has_plan(Phase::InterimReport));
    }
}
