//! The checks and their findings.

use std::collections::{BTreeMap, HashMap};
use std::fmt;

use crate::geo;
use crate::plan::{Coord, Crs, Feature, Format, Geometry, Layer, Plan, Value, file_name};
use crate::spec::{Edition, FieldType, LayerKind, Need, Phase, Shape};

mod counts;
mod delivery;
mod json;
mod message;
mod network;
mod relations;

pub use counts::Counts;
pub use message::{Arg, Key, Lang, Message, Term};
pub(crate) use message::{json as json_terms, targets};
pub use network::SAME_PLACE;
pub use relations::compare;

/// How sure a finding is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    /// A rule the GIS-Nebenbestimmungen state is broken.
    Error,
    /// Allowed, but reviewers commonly ask about it: a required field left empty, which is allowed only in exceptional
    /// cases, or a plan that does not hang together.
    Warning,
}

impl Severity {
    /// The word for it: *Fehler*/*Hinweis*, *error*/*warning*.
    pub fn text(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Severity::Error, Lang::De) => "Fehler",
            (Severity::Warning, Lang::De) => "Hinweis",
            (Severity::Error, Lang::En) => "error",
            (Severity::Warning, Lang::En) => "warning",
        }
    }
}

/// German.
impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.text(Lang::De))
    }
}

/// What a finding is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Rule {
    /// Checked in a phase without a network plan: 6.0 phase 1 (online platform) and phase 3 (digital construction
    /// supervision). Warning.
    NoPlanInPhase,
    /// The submission is larger than the edition allows: 200 MByte (5.1), 250 MByte (6.0).
    TooLarge,
    /// A Shapefile where edition 6.0 allows only GeoJSON.
    WrongFormat,
    /// The archive holds files that are part of no layer, a `.cpg` among them: an error in 5.1 (1.2), a warning in
    /// 6.0. One finding names them all.
    ExtraFile,
    /// Shapefiles given as separate files, checked as if packed: they are submitted as one ZIP (5.1 1.2). Warning.
    NotPacked,
    /// A Shapefile lacks one of SHP, SHX, DBF and PRJ.
    PartMissing,
    /// A layer cannot be read.
    Unreadable,
    /// A layer states another coordinate system than the edition requires.
    WrongCrs,
    /// A layer states no coordinate system (5.1). Warning.
    CrsNotStated,
    /// Positions outside Germany: an error when they are no degrees (usually metres), a warning when they are degrees
    /// of another country.
    OutsideGermany,
    /// No layer fits the edition checked, but the other edition's do. Warning.
    OtherEdition,
    /// A layer the plan cannot be matched to. Warning.
    UnknownLayer,
    /// The same layer twice.
    DuplicateLayer,
    /// A layer required in this phase is missing.
    LayerMissing,
    /// A field required in this phase is missing from a layer.
    FieldMissing,
    /// A required field is empty: allowed only in exceptional cases. Warning.
    FieldEmpty,
    /// A value of the wrong type: text in a number field, or a number in a text field.
    WrongType,
    /// A count or length below zero. Warning.
    NegativeValue,
    /// A value the field does not allow.
    ValueNotAllowed,
    /// "Sonstige" without the explanation that must go with it.
    ExplanationMissing,
    /// An id given twice in a layer.
    DuplicateId,
    /// A reference to an id the target layer does not have.
    UnknownReference,
    /// `id_netze` names something other than an HÜP/ApL, GF-Vt or GF-HVt (5.1). Warning.
    UnexpectedReference,
    /// References that lead in a circle: who feeds whom, which duct lies in which. An error in 6.0, which asks for a
    /// clear direction (2.5.3, 2.5.4); a warning in 5.1.
    ReferenceCycle,
    /// An HÜP/ApL that nothing feeds: `id_tech` -1 (5.1), no row of 4.3 (6.0 2.5.3), in phase 4. Warning.
    NotFed,
    /// A connection or duct that no auxiliary table places in a duct or trench (6.0). Warning.
    NotAssigned,
    /// A `uuid` that is no address of the project area (6.0). Warning.
    NotInProjectArea,
    /// A connection in both Trasse_Verbindung and Verbindung_Leerrohr (6.0 2.5.4). Warning.
    CableInTrenchAndDuct,
    /// A feature without geometry.
    NoGeometry,
    /// A line in a point layer or the other way round.
    WrongGeometry,
    /// An invalid geometry, such as a line of one point.
    InvalidGeometry,
    /// A given length shorter than the line drawn: `lae_kabel` (an error in 5.1), `lae_lr` and `lae_mit` (warnings).
    LengthTooShort,
    /// `anzahl_f_a` is no multiple of the fibres `verb_art` names. Warning.
    FibreCount,
    /// More reserve than there is: `lr_reserv` or `f_a_reserv`.
    ReserveTooLarge,
    /// A line end that touches neither a point of Bauten und Netztechnik nor another line of its layer, at a vertex or
    /// between two. Warning.
    LooseEnd,
    /// A network distributor without a housing (art 30) at the same place (5.1). Warning.
    HousingMissing,
    /// Several HÜP/ApL at the same place. Warning.
    SeveralConnectionPoints,
    /// A connection or duct whose line does not run along a duct or trench: a clear offset (5.1). Warning.
    NotAlongRoute,
    /// A new connection (`zustand` 1) that runs in no duct and is not marked as overhead (5.1, checklist). Warning.
    NoDuct,
    /// Trassenbau along an existing duct (`zustand` 1, 3, 4) without a new one (5.1, checklist). Warning.
    TrenchOverExistingDuct,
    /// A check left out because the plan is too large for it. Warning.
    CheckSkipped,
    /// An id of the previous submission is gone. Warning.
    IdGone,
    /// Objects of the previous submission are at the same place under another id (6.0 2.3, 2.5.2): one finding per
    /// layer. Warning.
    IdChanged,
    /// A required file of the dBÜ delivery is missing, or a file the mesh names (6.0 2.4.2).
    FileMissing,
    /// The point format lacks GPS time or RGB, or no dimension holds a confidence value (6.0 2.4.2).
    PointCloudField,
    /// The point cloud states another height system than DHHN2016, or none (6.0 2.4.2).
    HeightSystem,
    /// The trajectory records at less than 5 Hz, has gaps, or its time runs backwards (6.0 2.4.2).
    RecordingRate,
    /// A scan shorter than 2 m or longer than 100 m (6.0 2.4.2).
    ScanLength,
    /// A photo's EXIF lacks the time of capture or the position (6.0 2.4.2).
    ExifMissing,
    /// Far fewer photos than about one every two metres (6.0 2.4.2). Warning.
    FewPhotos,
    /// A stated positional accuracy over 0.10 m (6.0 2.4.2).
    AccuracyTooLow,
    /// `x` and `y` of a CSV the other way round (5.1 3.1.1). Warning.
    CoordinatesSwapped,
    /// A CSV not in UTF-8. Warning.
    Encoding,
    /// An address of the project area that no HÜP/ApL names by `uuid` (6.0). Warning.
    NoConnectionPoint,
}

impl Rule {
    /// The severity of the rule in an edition, before a check makes a finding milder.
    fn severity(self, edition: Edition) -> Severity {
        use Rule::*;
        match self {
            NoPlanInPhase
            | CrsNotStated
            | OtherEdition
            | UnknownLayer
            | FieldEmpty
            | UnexpectedReference
            | NotAssigned
            | NotInProjectArea
            | CableInTrenchAndDuct
            | LooseEnd
            | HousingMissing
            | SeveralConnectionPoints
            | NotAlongRoute
            | NoDuct
            | TrenchOverExistingDuct
            | CheckSkipped
            | NotPacked
            | NegativeValue
            | NotFed
            | FibreCount
            | IdGone
            | IdChanged
            | FewPhotos
            | CoordinatesSwapped
            | Encoding
            | NoConnectionPoint => Severity::Warning,
            LengthTooShort | ExtraFile if edition == Edition::V6_0 => Severity::Warning,
            _ => Severity::Error,
        }
    }

    /// Whether the finding is about a place, so the text names the position of each feature.
    pub fn is_about_place(self) -> bool {
        use Rule::*;
        matches!(
            self,
            LooseEnd
                | SeveralConnectionPoints
                | HousingMissing
                | NotAlongRoute
                | NoDuct
                | TrenchOverExistingDuct
                | OutsideGermany
                | IdChanged
                | NoConnectionPoint
        )
    }
}

/// A feature a finding names.
#[derive(Clone, Debug, PartialEq)]
pub struct FeatureRef {
    /// The record number in the file, counted from 0 as a GIS does: a record the DBF marks as deleted counts too.
    pub index: usize,
    /// The value of the layer's id field (`id`, `b_n_id`, `uuid` …), if it has one.
    pub id: Option<String>,
    /// Where the finding is, as in the file (x longitude, y latitude): the loose end of a line, the point of a point
    /// feature, otherwise the first position of the line. `None` for tables.
    pub position: Option<Coord>,
}

/// A position as text: `9.500000, 51.000000`; two decimals for values outside degrees, such as metres.
pub(crate) struct Place(pub(crate) Coord);

impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Coord { x, y } = self.0;
        if x.abs() <= 180.0 && y.abs() <= 90.0 {
            write!(f, "{x:.6}, {y:.6}")
        } else {
            write!(f, "{x:.2}, {y:.2}")
        }
    }
}

/// One finding: a rule, where it applies, and the features it applies to.
#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    /// What the finding is about.
    pub rule: Rule,
    /// Error or warning.
    pub severity: Severity,
    /// The layer, as recognised.
    pub kind: Option<LayerKind>,
    /// The section of the edition that lists the layer, such as `4.11`.
    pub section: Option<&'static str>,
    /// The layer's file name without extension.
    pub layer: Option<String>,
    /// The field.
    pub field: Option<String>,
    /// The features, in order. Findings that differ only in the feature are merged.
    pub features: Vec<FeatureRef>,
    /// What is wrong, in the words of the GIS-Nebenbestimmungen: a key and its values, as text in German or English.
    pub message: Message,
}

impl Finding {
    /// A finding of the message's rule, an error until made a warning.
    pub(crate) fn new(message: Message) -> Finding {
        Finding {
            rule: message.key().rule(),
            severity: Severity::Error,
            kind: None,
            section: None,
            layer: None,
            field: None,
            features: Vec::new(),
            message,
        }
    }

    /// The finding as one line of text in a language, as the text report writes it.
    pub fn display(&self, lang: Lang) -> impl fmt::Display + '_ {
        Line { finding: self, lang }
    }

    fn warning(mut self) -> Finding {
        self.severity = Severity::Warning;
        self
    }
}

/// Writes text from a plan with its control characters escaped, so a file name cannot steer a terminal.
struct Clean<'a>(&'a str);

impl fmt::Display for Clean<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for c in self.0.chars() {
            if c.is_control() {
                write!(f, "{}", c.escape_unicode())?;
            } else {
                fmt::Write::write_char(f, c)?;
            }
        }
        Ok(())
    }
}

/// German.
impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.display(Lang::De).fmt(f)
    }
}

struct Line<'a> {
    finding: &'a Finding,
    lang: Lang,
}

impl fmt::Display for Line<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (finding, lang) = (self.finding, self.lang);
        write!(f, "{}", capitalised(finding.severity.text(lang)))?;
        let label = match (finding.section, finding.kind) {
            (Some(section), Some(kind)) => Some(format!("{section} {}", kind.title())),
            (None, Some(kind)) => Some(kind.title().to_string()),
            _ => None,
        };
        match (&label, &finding.layer) {
            (Some(label), Some(name)) if name != label => write!(f, " in {label} ({})", Clean(name))?,
            (Some(label), _) => write!(f, " in {label}")?,
            (None, Some(name)) => write!(f, " in {}", Clean(name))?,
            (None, None) => {}
        }
        if let Some(field) = &finding.field {
            write!(f, ", {}", Clean(field))?;
        }
        write!(f, ": {}", Clean(&finding.message.text(lang)))?;
        const SHOWN: usize = 5;
        let place = finding.rule.is_about_place();
        let (object, at) = match lang {
            Lang::De => ("Objekt", "bei"),
            Lang::En => ("object", "at"),
        };
        for (i, feature) in finding.features.iter().take(SHOWN).enumerate() {
            f.write_str(if i == 0 { " – " } else { ", " })?;
            write!(f, "{object} {}", feature.index + 1)?;
            if let Some(id) = &feature.id {
                write!(f, " (id {})", Clean(id))?;
            }
            if let (true, Some(position)) = (place, feature.position) {
                write!(f, " {at} {}", Place(position))?;
            }
        }
        let rest = finding.features.len().saturating_sub(SHOWN);
        if rest > 0 {
            match lang {
                Lang::De => write!(f, " und {rest} weitere")?,
                Lang::En => write!(f, " and {rest} more")?,
            }
        }
        Ok(())
    }
}

fn capitalised(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map(|c| c.to_uppercase().chain(chars).collect()).unwrap_or_default()
}

/// What [`check`] found.
#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    /// The edition checked against.
    pub edition: Edition,
    /// The phase checked for.
    pub phase: Phase,
    /// The findings: errors first, then warnings; each in the order of the files and layers. A hint that the plan
    /// belongs to the other edition ([`Rule::OtherEdition`]) opens the list: it explains the errors that follow.
    pub findings: Vec<Finding>,
    /// Addresses, end users and HÜP/ApL, to compare with the financial plan.
    pub counts: Counts,
}

impl Report {
    /// The findings with [`Severity::Error`].
    pub fn errors(&self) -> impl Iterator<Item = &Finding> {
        self.findings.iter().filter(|f| f.severity == Severity::Error)
    }

    /// The findings with [`Severity::Warning`].
    pub fn warnings(&self) -> impl Iterator<Item = &Finding> {
        self.findings.iter().filter(|f| f.severity == Severity::Warning)
    }

    /// Whether any finding is an error.
    pub fn has_errors(&self) -> bool {
        self.errors().next().is_some()
    }

    /// Adds findings, such as those of [`compare`], keeping errors first.
    pub fn extend(&mut self, findings: impl IntoIterator<Item = Finding>) {
        self.findings.extend(findings);
        self.findings.sort_by_key(order);
    }
}

impl Report {
    /// The first line of the text report: edition, phase, how many errors and warnings.
    pub fn summary(&self, lang: Lang) -> String {
        let errors = self.errors().count();
        let warnings = self.findings.len() - errors;
        let mut phase = String::new();
        Arg::Phase(self.phase).write(&mut phase, lang);
        match lang {
            Lang::De => {
                let hints = if warnings == 1 { "Hinweis" } else { "Hinweise" };
                format!("GIS-NB {}, {phase}: {errors} Fehler, {warnings} {hints}", self.edition)
            }
            Lang::En => {
                let plural =
                    |n: usize, word: &str| if n == 1 { format!("1 {word}") } else { format!("{n} {word}s") };
                format!(
                    "GIS-NB {}, {phase}: {}, {}",
                    self.edition,
                    plural(errors, "error"),
                    plural(warnings, "warning")
                )
            }
        }
    }

    /// The text report in a language: the summary, then a line per finding.
    pub fn display(&self, lang: Lang) -> impl fmt::Display + '_ {
        Text { report: self, lang }
    }
}

/// How many findings of one key, layer and field the text report writes out.
const SHOWN_OF_A_KIND: usize = 10;

struct Text<'a> {
    report: &'a Report,
    lang: Lang,
}

impl fmt::Display for Text<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{}", self.report.summary(self.lang))?;
        if let Some(line) = self.report.counts.line(self.lang) {
            writeln!(f, "{line}")?;
        }
        // A mistake made in every object would bury the others: ten of a kind are written, the rest counted.
        let kind = |f: &'_ Finding| (f.message.key(), f.kind, f.layer.clone(), f.field.clone());
        let mut left: HashMap<_, usize> = HashMap::new();
        for finding in &self.report.findings {
            *left.entry(kind(finding)).or_default() += 1;
        }
        let mut written: HashMap<_, usize> = HashMap::new();
        for finding in &self.report.findings {
            let kind = kind(finding);
            let total = left.get(&kind).copied().unwrap_or_default();
            let n = written.entry(kind).or_default();
            *n += 1;
            if *n <= SHOWN_OF_A_KIND {
                writeln!(f, "{}", finding.display(self.lang))?;
            }
            if *n == SHOWN_OF_A_KIND && total > SHOWN_OF_A_KIND {
                let rest = total - SHOWN_OF_A_KIND;
                match self.lang {
                    Lang::De => writeln!(f, "  … und {rest} weitere dieser Art (alle im JSON-Bericht)")?,
                    Lang::En => writeln!(f, "  … and {rest} more of this kind (all in the JSON report)")?,
                }
            }
        }
        Ok(())
    }
}

/// German.
impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.display(Lang::De).fmt(f)
    }
}

/// What findings that are merged share: key, layer kind and file, field, and the values of the message.
type MergeKey = (Key, Option<LayerKind>, Option<String>, Option<String>, String);

/// Merges findings that differ only in their features, unless a finding is one cause of its own.
struct Findings {
    list: Vec<Finding>,
    index: HashMap<MergeKey, usize>,
}

impl Findings {
    fn new() -> Findings {
        Findings { list: Vec::new(), index: HashMap::new() }
    }

    fn push(&mut self, finding: Finding) {
        let values = match finding.message.values() {
            [] => String::new(),
            // Lengths as the text shows them: findings that read the same are one.
            values => values.iter().fold(String::new(), |key, (name, value)| match value {
                Arg::Metres(n) => format!("{key}{name}{n:.1};"),
                value => format!("{key}{name}{value:?};"),
            }),
        };
        let key = (finding.message.key(), finding.kind, finding.layer.clone(), finding.field.clone(), values);
        match self.index.get(&key) {
            Some(&i) => self.list[i].features.extend(finding.features),
            None => {
                self.index.insert(key, self.list.len());
                self.list.push(finding);
            }
        }
    }

    /// A finding whose objects belong together, such as one site or one cycle: never merged with another.
    fn push_group(&mut self, finding: Finding) {
        self.list.push(finding);
    }

    fn into_report(self, edition: Edition, phase: Phase) -> Report {
        let mut findings = self.list;
        findings.sort_by_key(order);
        Report { edition, phase, findings, counts: Counts::default() }
    }
}

/// The order of a report: the hint that explains the whole report, then errors, then warnings. Stable within each.
fn order(f: &Finding) -> (bool, Severity) {
    (f.rule != Rule::OtherEdition, f.severity)
}

/// Where a finding goes: a layer of an edition, and maybe a feature and a field.
#[derive(Clone, Copy)]
struct At<'a> {
    layer: &'a Layer,
    kind: LayerKind,
    edition: Edition,
}

impl<'a> At<'a> {
    fn new(layer: &'a Layer, kind: LayerKind, edition: Edition) -> At<'a> {
        At { layer, kind, edition }
    }

    fn finding(&self, field: Option<&str>, feature: Option<usize>, message: Message) -> Finding {
        let features = feature.map(|i| self.feature_ref(i, None)).into_iter().collect();
        self.with(field, features, message)
    }

    /// A finding about one feature at a given position, such as a line end.
    fn finding_at(&self, feature: usize, position: Coord, message: Message) -> Finding {
        self.with(None, vec![self.feature_ref(feature, Some(position))], message)
    }

    fn with(&self, field: Option<&str>, features: Vec<FeatureRef>, message: Message) -> Finding {
        let rule = message.key().rule();
        Finding {
            rule,
            severity: rule.severity(self.edition),
            kind: Some(self.kind),
            section: self.kind.section(self.edition),
            layer: Some(self.layer.name.clone()),
            field: field.map(str::to_string),
            features,
            message,
        }
    }

    /// The feature at `index`, with `position` or else the first position of its geometry.
    fn feature_ref(&self, index: usize, position: Option<Coord>) -> FeatureRef {
        let feature = self.layer.features.get(index);
        let id = self
            .kind
            .id_field(self.edition)
            .and_then(|f| feature.map(|feature| feature.get(f)))
            .and_then(id_key);
        let position = position
            .or_else(|| feature.and_then(|f| f.geometry.as_ref()).and_then(|g| g.coords().next().copied()));
        FeatureRef { index: self.layer.record(index), id, position }
    }

    fn column(&self, field: &str) -> Option<usize> {
        self.layer.column(field)
    }
}

/// A whole number, also from a number field with decimals such as `12.00`.
pub(crate) fn integer(value: &Value) -> Option<i64> {
    match value {
        Value::Integer(i) => Some(*i),
        Value::Float(f) if f.fract() == 0.0 && f.abs() < 9e15 => Some(*f as i64),
        _ => None,
    }
}

/// An id as text, the same for `7`, `7.0` and `"7"`; `None` when empty.
pub(crate) fn id_key(value: &Value) -> Option<String> {
    if value.is_empty() {
        return None;
    }
    Some(match value {
        Value::Text(t) => t.trim().to_string(),
        other => integer(other).map_or_else(|| other.to_string(), |v| v.to_string()),
    })
}

/// Checks a plan for a phase against an edition of the GIS-Nebenbestimmungen.
///
/// The report never says that a plan is accepted: the plan is reviewed by the authority. It lists what breaks a rule
/// of the GIS-Nebenbestimmungen ([`Severity::Error`]) and what reviewers commonly ask about ([`Severity::Warning`]).
/// A plan that cannot be read is a report with findings, never a panic.
pub fn check(plan: &Plan, edition: Edition, phase: Phase) -> Report {
    let mut out = Findings::new();
    if edition == Edition::V6_0 && phase == Phase::InterimReport {
        // The dBÜ replaces the plan (2.3.3): its delivery is checked; GeoJSON that is no layer of the plan is its
        // vector data.
        let (network, vector): (Vec<&Layer>, Vec<&Layer>) =
            plan.layers.iter().partition(|l| l.kind(edition).is_some());
        if !network.is_empty() {
            out.push(Finding::new(Message::new(Key::NoPlanInPhaseConstruction)).warning());
        }
        delivery::check(&plan.delivery, &vector, &mut out);
        return out.into_report(edition, phase);
    }
    if !edition.has_plan(phase) {
        out.push(Finding::new(Message::new(Key::NoPlanInPhaseMarketSurvey)).warning());
        return out.into_report(edition, phase);
    }
    if !plan.delivery.is_empty() {
        let files = Arg::Names(plan.delivery.files());
        out.push(Finding::new(Message::new(Key::ExtraFileDelivery).with("files", files)).warning());
    }
    for finding in extra_files(plan, edition) {
        out.push(finding);
    }
    let mut unread: Vec<LayerKind> = Vec::new();
    for note in &plan.notes {
        // 6.0 allows no Shapefile at all: its parts are not counted.
        if edition == Edition::V6_0 && note.rule == Rule::PartMissing {
            continue;
        }
        let mut note = note.clone();
        note.severity = note.rule.severity(edition);
        // A layer that is there but cannot be read is named once, not missing as well.
        unread.extend(note.layer.as_deref().and_then(|l| LayerKind::named(edition, file_name(l))));
        out.push(note);
    }
    if !plan.sidecars.is_empty() {
        let files = Arg::Names(plan.sidecars.clone());
        out.push(Finding::new(Message::new(Key::ExtraFileLoose).with("files", files)).warning());
    }
    // 6.0 allows no Shapefile, packed or not: `WrongFormat` says so per layer.
    if edition == Edition::V5_1 && !plan.loose.is_empty() {
        out.push(Finding::new(Message::new(Key::NotPacked)).warning());
        for (path, loose) in &plan.loose {
            let missing = loose.missing();
            if !missing.is_empty() {
                let name = file_name(path);
                let mut finding =
                    Finding::new(Message::new(Key::PartMissing).with("parts", Arg::Names(missing)));
                finding.layer = Some(name.to_string());
                unread.extend(LayerKind::named(edition, name));
                out.push(finding);
            }
        }
    }
    if plan.size > edition.max_size() {
        out.push(Finding::new(
            Message::new(Key::TooLarge)
                .int("size", plan.size.div_ceil(1 << 20))
                .int("limit", edition.max_size() >> 20),
        ));
    }

    let kinds: Vec<Option<LayerKind>> = plan.layers.iter().map(|l| l.kind(edition)).collect();
    // The project area looks alike in both editions: only the network tells them apart.
    let network = |kind: Option<LayerKind>| {
        kind.is_some_and(|k| !matches!(k, LayerKind::SurveyArea | LayerKind::TenderArea))
    };
    if !kinds.iter().copied().any(network) {
        let other = edition.other();
        if plan.layers.iter().any(|l| network(l.kind(other))) {
            out.push(
                Finding::new(
                    Message::new(Key::OtherEdition)
                        .text_value("other", other.to_string())
                        .text_value("edition", edition.to_string()),
                )
                .warning(),
            );
            // What the edition requires is still missing; the layers of the other edition are not checked.
            missing_layers(&[], edition, phase, &mut out);
            return out.into_report(edition, phase);
        }
    }

    let mut layers: BTreeMap<LayerKind, &Layer> = BTreeMap::new();
    for (layer, kind) in plan.layers.iter().zip(kinds) {
        let Some(kind) = kind else {
            let mut finding =
                Finding::new(Message::new(Key::UnknownLayer).text_value("edition", edition.to_string()))
                    .warning();
            finding.layer = Some(layer.name.clone());
            out.push(finding);
            continue;
        };
        let at = At::new(layer, kind, edition);
        match (edition, layer.format) {
            (Edition::V6_0, Format::Shapefile) => out.push(at.finding(
                None,
                None,
                Message::new(Key::WrongFormat).text_value("format", "Shapefile"),
            )),
            (Edition::V6_0, Format::Csv) => {
                out.push(at.finding(None, None, Message::new(Key::WrongFormat).text_value("format", "CSV")))
            }
            (Edition::V5_1, Format::Csv) if phase != Phase::MarketSurvey => {
                out.push(at.finding(None, None, Message::new(Key::WrongFormatCsvPhase)))
            }
            _ => {}
        }
        if layers.contains_key(&kind) {
            out.push(at.finding(None, None, Message::new(Key::DuplicateLayer)));
            continue;
        }
        layers.insert(kind, layer);
        check_layer(&at, phase, &mut out);
    }
    unread.extend(layers.keys());
    missing_layers(&unread, edition, phase, &mut out);
    relations::check(&layers, edition, phase, &mut out);
    network::check(&layers, edition, &mut out);
    counts::without_connection_point(&layers, edition, phase, &mut out);
    let mut report = out.into_report(edition, phase);
    report.counts = counts::counts(&layers);
    report
}

/// The files of the archives that belong to no layer, and macOS metadata, a cause of its own: an error in 5.1 (1.2),
/// a warning in 6.0, which says nothing about other files.
fn extra_files(plan: &Plan, edition: Edition) -> Vec<Finding> {
    let (names, macos) = match edition {
        Edition::V5_1 => (Key::ExtraFile, Key::ExtraFileMacos),
        Edition::V6_0 => (Key::ExtraFileUnchecked, Key::ExtraFileMacosUnchecked),
    };
    let mut out = Vec::new();
    if !plan.extra_files.is_empty() {
        out.push(Finding::new(Message::new(names).with("files", Arg::Names(plan.extra_files.clone()))));
    }
    if plan.macos_files > 0 {
        out.push(Finding::new(Message::new(macos).int("count", plan.macos_files)));
    }
    for finding in &mut out {
        finding.severity = Rule::ExtraFile.severity(edition);
    }
    out
}

fn missing_layers(present: &[LayerKind], edition: Edition, phase: Phase, out: &mut Findings) {
    for &kind in edition.kinds() {
        if kind.required_in(edition, phase) && !present.contains(&kind) {
            let mut finding = Finding::new(Message::new(Key::LayerMissing).with("phase", Arg::Phase(phase)));
            finding.kind = Some(kind);
            finding.section = kind.section(edition);
            out.push(finding);
        }
    }
}

fn check_layer(at: &At<'_>, phase: Phase, out: &mut Findings) {
    let (layer, kind, edition) = (at.layer, at.kind, at.edition);
    if kind.shape() != Shape::Table {
        let wrong = match (edition, &layer.crs) {
            (Edition::V5_1, Crs::Etrs89) | (Edition::V6_0, Crs::Wgs84 | Crs::Unstated) => None,
            (Edition::V5_1, Crs::Unstated) => {
                // GeoJSON without `crs` means WGS84 (RFC 7946), as QGIS and GDAL write it with RFC7946=YES.
                let key = match layer.format {
                    Format::GeoJson => Key::CrsNotStatedRfc7946,
                    _ => Key::CrsNotStated,
                };
                out.push(at.finding(None, None, Message::new(key)));
                None
            }
            (_, Crs::Etrs89) => Some("ETRS89 (EPSG:4258)".to_string()),
            (_, Crs::Wgs84) => Some("WGS84 (EPSG:4326)".to_string()),
            (_, Crs::Other(name)) => Some(name.clone()),
        };
        if let Some(name) = wrong {
            let required = match edition {
                Edition::V5_1 => "ETRS89 (EPSG:4258)",
                Edition::V6_0 => "WGS84 (EPSG:4326)",
            };
            out.push(at.finding(
                None,
                None,
                Message::new(Key::WrongCrs).text_value("crs", name).text_value("required", required),
            ));
        }
    }

    let fields = kind.fields(edition);
    // GeoJSON names its fields only in its features: an empty one cannot lack any, and a writer that leaves out null
    // values drops a conditional field from every feature where it does not apply. A DBF and a CSV name them once.
    let schema = layer.format != Format::GeoJson;
    let knows_fields = schema || !layer.features.is_empty();
    let conditional =
        |need: Need| matches!(need, Need::If { .. } | Need::Unless { .. } | Need::Explains { .. });
    for field in fields {
        if knows_fields
            && field.required_in(phase)
            && (field.need != Need::CsvOnly || layer.format == Format::Csv)
            && !(conditional(field.need) && !schema)
            && !layer.has(field.name)
        {
            out.push(at.finding(
                Some(field.name),
                None,
                Message::new(Key::FieldMissing).with("phase", Arg::Phase(phase)),
            ));
        }
    }
    let columns: Vec<Option<usize>> = fields.iter().map(|f| at.column(f.name)).collect();
    let conditions: Vec<Option<usize>> = fields
        .iter()
        .map(|f| match f.need {
            Need::Explains { field, .. } | Need::If { field, .. } | Need::Unless { field, .. } => {
                at.column(field)
            }
            _ => None,
        })
        .collect();
    let id_column = kind.id_field(edition).and_then(|f| at.column(f));
    let (empty, empty_if) = match edition {
        Edition::V5_1 => (Key::FieldEmpty, Key::FieldEmptyIf),
        Edition::V6_0 => (Key::FieldEmptyNull, Key::FieldEmptyIfNull),
    };

    let mut ids: HashMap<String, (usize, bool)> = HashMap::new();
    for (i, feature) in layer.features.iter().enumerate() {
        if kind.shape() != Shape::Table {
            check_geometry(at, i, feature, out);
        }
        for ((field, &column), &condition) in fields.iter().zip(&columns).zip(&conditions) {
            let value = feature.at(column);
            let holds = |values: &[i64]| integer(feature.at(condition)).is_some_and(|v| values.contains(&v));
            if value.is_empty() {
                // A missing column is a missing field, reported once above; in GeoJSON a conditional one is empty.
                if column.is_none() && (schema || !conditional(field.need)) {
                    continue;
                }
                let message = match field.need {
                    Need::Always if field.required_in(phase) => Some(Message::new(empty)),
                    Need::If { field: other, values } if field.required_in(phase) && holds(values) => Some(
                        Message::new(empty_if)
                            .text_value("other", other)
                            .text_value("value", feature.at(condition).to_string()),
                    ),
                    Need::Unless { values, .. } if field.required_in(phase) && !holds(values) => {
                        Some(Message::new(empty))
                    }
                    Need::Explains { field: other, value } if field.required_in(phase) && holds(&[value]) => {
                        Some(
                            Message::new(Key::ExplanationMissing)
                                .text_value("other", other)
                                .int("value", value),
                        )
                    }
                    _ => None,
                };
                if let Some(message) = message {
                    out.push(at.finding(Some(field.name), Some(i), message));
                }
                continue;
            }
            let quantity = field.is_quantity();
            match field.field_type {
                FieldType::Integer => match integer(value) {
                    None => {
                        out.push(at.finding(Some(field.name), Some(i), Message::new(Key::WrongTypeInteger)))
                    }
                    Some(v) if !field.allowed.is_empty() && !field.allowed.contains(&v) => {
                        out.push(at.finding(
                            Some(field.name),
                            Some(i),
                            Message::new(Key::ValueNotAllowed).int("value", v),
                        ))
                    }
                    Some(v) if v < 0 && quantity => out.push(negative(at, field.name, i, v as f64)),
                    Some(_) => {}
                },
                FieldType::Float => match value.as_number() {
                    None => {
                        out.push(at.finding(Some(field.name), Some(i), Message::new(Key::WrongTypeNumber)))
                    }
                    Some(v) if v < 0.0 && quantity => out.push(negative(at, field.name, i, v)),
                    Some(_) => {}
                },
                FieldType::Text => {
                    let key = match value {
                        Value::Text(_) => continue,
                        Value::Bool(_) => Key::WrongTypeTextBool,
                        _ => Key::WrongTypeText,
                    };
                    out.push(at.finding(Some(field.name), Some(i), Message::new(key)));
                }
            }
        }
        if let Some(key) = id_key(feature.at(id_column)) {
            let id_field = kind.id_field(edition);
            let message = Message::new(Key::DuplicateId).text_value("field", id_field.unwrap_or("id"));
            match ids.get_mut(&key) {
                Some((first, seen)) => {
                    if !*seen {
                        out.push(at.finding(id_field, Some(*first), message.clone()));
                        *seen = true;
                    }
                    out.push(at.finding(id_field, Some(i), message));
                }
                None => {
                    ids.insert(key, (i, false));
                }
            }
        }
    }
}

fn negative(at: &At<'_>, field: &str, feature: usize, value: f64) -> Finding {
    at.finding(Some(field), Some(feature), Message::new(Key::NegativeValue).with("value", Arg::Number(value)))
}

fn check_geometry(at: &At<'_>, i: usize, feature: &Feature, out: &mut Findings) {
    let Some(geometry) = &feature.geometry else {
        out.push(at.finding(None, Some(i), Message::new(Key::NoGeometry)));
        return;
    };
    match (at.kind.shape(), geometry) {
        (Shape::Point, Geometry::Points(points)) if points.len() == 1 => {}
        (Shape::Point, Geometry::Points(points)) if points.is_empty() => {
            out.push(at.finding(None, Some(i), Message::new(Key::InvalidGeometryEmptyPoint)));
            return;
        }
        (Shape::Point, Geometry::Points(_)) => {
            out.push(at.finding(None, Some(i), Message::new(Key::WrongGeometryMultiPoint)));
        }
        (Shape::Point, _) => {
            out.push(at.finding(None, Some(i), Message::new(Key::WrongGeometryPoint)));
            return;
        }
        (_, Geometry::Lines(parts)) => {
            if parts.is_empty() || parts.iter().any(|part| !has_length(part)) {
                out.push(at.finding(None, Some(i), Message::new(Key::InvalidGeometryOnePoint)));
            }
        }
        (_, _) => {
            out.push(at.finding(None, Some(i), Message::new(Key::WrongGeometryLine)));
            return;
        }
    }
    let (system, section) = match at.edition {
        Edition::V5_1 => ("ETRS89", "1.2"),
        Edition::V6_0 => ("WGS84", "2.2"),
    };
    if geometry.coords().any(|c| !c.x.is_finite() || !c.y.is_finite()) {
        out.push(at.finding(None, Some(i), Message::new(Key::InvalidGeometryNotFinite)));
    } else if let Some(&c) = geometry.coords().find(|c| c.x.abs() > 180.0 || c.y.abs() > 90.0) {
        // Metres where degrees belong: the coordinate system the edition requires is not used.
        out.push(at.finding_at(
            i,
            c,
            Message::new(Key::OutsideGermanyMetres).text_value("crs", system).text_value("section", section),
        ));
    } else if let Some(&c) = geometry.coords().find(|c| !geo::in_germany(**c)) {
        // Degrees, but not in Germany: a mistake or a handover across the border, which the text does not forbid.
        out.push(at.finding_at(i, c, Message::new(Key::OutsideGermany)).warning());
    }
}

/// Whether a line has at least two different positions.
fn has_length(part: &[Coord]) -> bool {
    part.first().is_some_and(|first| part.iter().any(|c| c != first))
}
