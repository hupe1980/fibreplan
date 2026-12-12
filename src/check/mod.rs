//! The checks and their findings.

use std::collections::{BTreeMap, HashMap};
use std::fmt;

use crate::geo;
use crate::plan::{Coord, Crs, Feature, Format, Geometry, Layer, Plan, Value};
use crate::spec::{Edition, FieldType, LayerKind, Need, Phase, Shape};

mod json;
mod network;
mod relations;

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

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Severity::Error => "Fehler",
            Severity::Warning => "Hinweis",
        })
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
    /// More reserve than there is: `lr_reserv` or `f_a_reserv`.
    ReserveTooLarge,
    /// A line end that touches neither a point of Bauten und Netztechnik nor another line of its layer. Warning.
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
            | IdGone => Severity::Warning,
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
        )
    }
}

/// A feature a finding names.
#[derive(Clone, Debug, PartialEq)]
pub struct FeatureRef {
    /// The position in the layer, counted from 0.
    pub index: usize,
    /// The value of the layer's id field (`id`, `b_n_id`, `uuid` …), if it has one.
    pub id: Option<String>,
    /// Where the finding is, as in the file (x longitude, y latitude): the loose end of a line, the point of a point
    /// feature, otherwise the first position of the line. `None` for tables.
    pub position: Option<Coord>,
}

impl fmt::Display for FeatureRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Objekt {}", self.index + 1)?;
        if let Some(id) = &self.id {
            write!(f, " (id {})", Clean(id))?;
        }
        Ok(())
    }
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
    /// What is wrong, in the words of the GIS-Nebenbestimmungen.
    pub message: String,
}

impl Finding {
    pub(crate) fn new(rule: Rule, message: impl Into<String>) -> Finding {
        Finding {
            rule,
            severity: Severity::Error,
            kind: None,
            section: None,
            layer: None,
            field: None,
            features: Vec::new(),
            message: message.into(),
        }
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

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.severity)?;
        let label = match (self.section, self.kind) {
            (Some(section), Some(kind)) => Some(format!("{section} {}", kind.title())),
            (None, Some(kind)) => Some(kind.title().to_string()),
            _ => None,
        };
        match (&label, &self.layer) {
            (Some(label), Some(name)) if name != label => write!(f, " in {label} ({})", Clean(name))?,
            (Some(label), _) => write!(f, " in {label}")?,
            (None, Some(name)) => write!(f, " in {}", Clean(name))?,
            (None, None) => {}
        }
        if let Some(field) = &self.field {
            write!(f, ", {}", Clean(field))?;
        }
        write!(f, ": {}", Clean(&self.message))?;
        const SHOWN: usize = 5;
        let place = self.rule.is_about_place();
        for (i, feature) in self.features.iter().take(SHOWN).enumerate() {
            f.write_str(if i == 0 { " – " } else { ", " })?;
            write!(f, "{feature}")?;
            if let (true, Some(position)) = (place, feature.position) {
                write!(f, " bei {}", Place(position))?;
            }
        }
        if self.features.len() > SHOWN {
            write!(f, " und {} weitere", self.features.len() - SHOWN)?;
        }
        Ok(())
    }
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

impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let errors = self.errors().count();
        let warnings = self.findings.len() - errors;
        let hints = if warnings == 1 { "Hinweis" } else { "Hinweise" };
        writeln!(f, "GIS-NB {}, {}: {errors} Fehler, {warnings} {hints}", self.edition, self.phase)?;
        for finding in &self.findings {
            writeln!(f, "{finding}")?;
        }
        Ok(())
    }
}

/// What findings that are merged share: rule, layer kind and file, field and message.
type MergeKey = (Rule, Option<LayerKind>, Option<String>, Option<String>, String);

/// Merges findings that differ only in their features.
struct Findings {
    list: Vec<Finding>,
    index: HashMap<MergeKey, usize>,
}

impl Findings {
    fn new() -> Findings {
        Findings { list: Vec::new(), index: HashMap::new() }
    }

    fn push(&mut self, finding: Finding) {
        let key = (
            finding.rule,
            finding.kind,
            finding.layer.clone(),
            finding.field.clone(),
            finding.message.clone(),
        );
        match self.index.get(&key) {
            Some(&i) => self.list[i].features.extend(finding.features),
            None => {
                self.index.insert(key, self.list.len());
                self.list.push(finding);
            }
        }
    }

    fn into_report(self, edition: Edition, phase: Phase) -> Report {
        let mut findings = self.list;
        findings.sort_by_key(order);
        Report { edition, phase, findings }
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

    fn finding(
        &self,
        rule: Rule,
        field: Option<&str>,
        feature: Option<usize>,
        message: impl Into<String>,
    ) -> Finding {
        let features = feature.map(|i| self.feature_ref(i, None)).into_iter().collect();
        self.with(rule, field, features, message)
    }

    /// A finding about one feature at a given position, such as a line end.
    fn finding_at(&self, rule: Rule, feature: usize, position: Coord, message: impl Into<String>) -> Finding {
        self.with(rule, None, vec![self.feature_ref(feature, Some(position))], message)
    }

    fn with(
        &self,
        rule: Rule,
        field: Option<&str>,
        features: Vec<FeatureRef>,
        message: impl Into<String>,
    ) -> Finding {
        Finding {
            rule,
            severity: rule.severity(self.edition),
            kind: Some(self.kind),
            section: self.kind.section(self.edition),
            layer: Some(self.layer.name.clone()),
            field: field.map(str::to_string),
            features,
            message: message.into(),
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
        FeatureRef { index, id, position }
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
    if !edition.has_plan(phase) {
        let message = match phase {
            Phase::MarketSurvey => {
                "in Phase 1 werden die Daten über die Onlineplattform des Projektträgers erfasst (2.3.1), ein \
                 Netzplan ist nicht einzureichen"
            }
            _ => {
                "in Phase 3 ersetzt die digitale Bauüberwachung (dBÜ) die Fortschreibung des Netzplans (2.3.3); \
                 ihre Daten gehen über die TKU-Schnittstelle"
            }
        };
        out.push(Finding::new(Rule::NoPlanInPhase, message).warning());
        return out.into_report(edition, phase);
    }
    if let Some(finding) = extra_files(plan, edition) {
        out.push(finding);
    }
    for note in &plan.notes {
        // 6.0 allows no Shapefile at all: its parts are not counted.
        if edition == Edition::V6_0 && note.rule == Rule::PartMissing {
            continue;
        }
        let mut note = note.clone();
        note.severity = note.rule.severity(edition);
        out.push(note);
    }
    if plan.size > edition.max_size() {
        out.push(Finding::new(
            Rule::TooLarge,
            format!(
                "Einreichung mit {} MByte, erlaubt sind {} MByte",
                plan.size.div_ceil(1 << 20),
                edition.max_size() >> 20
            ),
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
                    Rule::OtherEdition,
                    format!(
                        "die Layer passen zur Version {other} der GIS-Nebenbestimmungen, geprüft wurde nach Version \
                         {edition}"
                    ),
                )
                .warning(),
            );
            // What the edition requires is still missing; the layers of the other edition are not checked.
            missing_layers(&BTreeMap::new(), edition, phase, &mut out);
            return out.into_report(edition, phase);
        }
    }

    let mut layers: BTreeMap<LayerKind, &Layer> = BTreeMap::new();
    for (layer, kind) in plan.layers.iter().zip(kinds) {
        let Some(kind) = kind else {
            let mut finding = Finding::new(
                Rule::UnknownLayer,
                format!("keinem Layer der GIS-Nebenbestimmungen {edition} zuzuordnen"),
            )
            .warning();
            finding.layer = Some(layer.name.clone());
            out.push(finding);
            continue;
        };
        let at = At::new(layer, kind, edition);
        if edition == Edition::V6_0 && layer.format == Format::Shapefile {
            out.push(at.finding(Rule::WrongFormat, None, None, "Shapefile, erlaubt ist nur GeoJSON (2.2)"));
        }
        if layers.contains_key(&kind) {
            out.push(at.finding(Rule::DuplicateLayer, None, None, "Layer mehrfach vorhanden"));
            continue;
        }
        layers.insert(kind, layer);
        check_layer(&at, phase, &mut out);
    }
    missing_layers(&layers, edition, phase, &mut out);
    relations::check(&layers, edition, &mut out);
    network::check(&layers, edition, &mut out);
    out.into_report(edition, phase)
}

/// The most extra files a finding names; the rest are counted.
const EXTRA_FILES_NAMED: usize = 20;

/// One finding for the files of the archives that belong to no layer: an error in 5.1 (1.2), a warning in 6.0, which
/// says nothing about other files.
fn extra_files(plan: &Plan, edition: Edition) -> Option<Finding> {
    let total = plan.extra_files.len() + usize::from(plan.macos_files > 0);
    if total == 0 {
        return None;
    }
    let mut list = plan.extra_files.iter().take(EXTRA_FILES_NAMED).cloned().collect::<Vec<_>>().join(", ");
    let rest = plan.extra_files.len().saturating_sub(EXTRA_FILES_NAMED);
    if rest > 0 {
        list.push_str(&format!(" und {rest} weitere"));
    }
    if plan.macos_files > 0 {
        let macos = "Metadaten von macOS (__MACOSX, ._*, .DS_Store), die beim Packen auf dem Mac entstehen";
        list = if list.is_empty() { macos.to_string() } else { format!("{list}; {macos}") };
    }
    let message = match edition {
        Edition::V5_1 => format!("im Archiv dürfen sich keine weiteren Dateien befinden (1.2): {list}"),
        Edition::V6_0 => format!("weitere Dateien im Archiv, nicht geprüft: {list}"),
    };
    let mut finding = Finding::new(Rule::ExtraFile, message);
    finding.severity = Rule::ExtraFile.severity(edition);
    Some(finding)
}

fn missing_layers(layers: &BTreeMap<LayerKind, &Layer>, edition: Edition, phase: Phase, out: &mut Findings) {
    for &kind in edition.kinds() {
        if kind.required_in(edition, phase) && !layers.contains_key(&kind) {
            let mut finding =
                Finding::new(Rule::LayerMissing, format!("fehlt; für die {phase} einzureichen"));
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
                out.push(at.finding(
                    Rule::CrsNotStated,
                    None,
                    None,
                    "kein Koordinatenreferenzsystem angegeben",
                ));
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
                Rule::WrongCrs,
                None,
                None,
                format!("Koordinatenreferenzsystem {name}, verlangt ist {required}"),
            ));
        }
    }

    let fields = kind.fields(edition);
    // GeoJSON names its fields only in its features: an empty one cannot lack any, and a writer that leaves out null
    // values drops a conditional field from every feature where it does not apply.
    let schema = layer.format == Format::Shapefile;
    let knows_fields = schema || !layer.features.is_empty();
    let conditional =
        |need: Need| matches!(need, Need::If { .. } | Need::Unless { .. } | Need::Explains { .. });
    for field in fields {
        if knows_fields
            && field.required_in(phase)
            && field.need != Need::CsvOnly
            && !(conditional(field.need) && !schema)
            && !layer.has(field.name)
        {
            out.push(at.finding(
                Rule::FieldMissing,
                Some(field.name),
                None,
                format!("Pflichtfeld für die {phase}"),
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
    let empty = match edition {
        Edition::V5_1 => "Pflichtfeld leer: nur in Ausnahmefällen zulässig",
        Edition::V6_0 => "Pflichtfeld leer: null nur in Ausnahmefällen zulässig (2.2)",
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
                    Need::Always if field.required_in(phase) => Some(empty.to_string()),
                    Need::If { field: other, values } if field.required_in(phase) && holds(values) => {
                        Some(format!("bei {other} {} {empty}", feature.at(condition)))
                    }
                    Need::Unless { values, .. } if field.required_in(phase) && !holds(values) => {
                        Some(empty.to_string())
                    }
                    Need::Explains { field: other, value } if field.required_in(phase) && holds(&[value]) => {
                        out.push(at.finding(
                            Rule::ExplanationMissing,
                            Some(field.name),
                            Some(i),
                            format!("bei {other} {value} (Sonstige) ist anzugeben, worum es sich handelt"),
                        ));
                        None
                    }
                    _ => None,
                };
                if let Some(message) = message {
                    out.push(at.finding(Rule::FieldEmpty, Some(field.name), Some(i), message));
                }
                continue;
            }
            match field.field_type {
                FieldType::Integer => match integer(value) {
                    None => {
                        out.push(at.finding(Rule::WrongType, Some(field.name), Some(i), "keine ganze Zahl"))
                    }
                    Some(v) if !field.allowed.is_empty() && !field.allowed.contains(&v) => {
                        out.push(at.finding(
                            Rule::ValueNotAllowed,
                            Some(field.name),
                            Some(i),
                            format!("Wert {v} nicht zulässig"),
                        ))
                    }
                    Some(_) => {}
                },
                FieldType::Float => {
                    if value.as_number().is_none() {
                        out.push(at.finding(Rule::WrongType, Some(field.name), Some(i), "keine Zahl"));
                    }
                }
                FieldType::Text => {
                    if value.as_text().is_none() {
                        out.push(at.finding(
                            Rule::WrongType,
                            Some(field.name),
                            Some(i),
                            "Text erwartet, Zahl gefunden (führende Nullen gehen verloren)",
                        ));
                    }
                }
            }
        }
        if let Some(key) = id_key(feature.at(id_column)) {
            let id_field = kind.id_field(edition);
            let message = format!("{} {key} mehrfach vergeben", id_field.unwrap_or("id"));
            match ids.get_mut(&key) {
                Some((first, seen)) => {
                    if !*seen {
                        out.push(at.finding(Rule::DuplicateId, id_field, Some(*first), message.clone()));
                        *seen = true;
                    }
                    out.push(at.finding(Rule::DuplicateId, id_field, Some(i), message));
                }
                None => {
                    ids.insert(key, (i, false));
                }
            }
        }
    }
}

fn check_geometry(at: &At<'_>, i: usize, feature: &Feature, out: &mut Findings) {
    let Some(geometry) = &feature.geometry else {
        out.push(at.finding(Rule::NoGeometry, None, Some(i), "Objekt ohne Geometrie"));
        return;
    };
    match (at.kind.shape(), geometry) {
        (Shape::Point, Geometry::Points(points)) if points.len() == 1 => {}
        (Shape::Point, Geometry::Points(points)) if points.is_empty() => {
            out.push(at.finding(Rule::InvalidGeometry, None, Some(i), "Punkt ohne Koordinaten"));
            return;
        }
        (Shape::Point, Geometry::Points(_)) => {
            out.push(at.finding(Rule::WrongGeometry, None, Some(i), "mehrere Punkte in einem Objekt"));
        }
        (Shape::Point, _) => {
            out.push(at.finding(
                Rule::WrongGeometry,
                None,
                Some(i),
                "Punkt-Layer, aber keine Punktgeometrie",
            ));
            return;
        }
        (_, Geometry::Lines(parts)) => {
            if parts.is_empty() || parts.iter().any(|part| !has_length(part)) {
                out.push(at.finding(
                    Rule::InvalidGeometry,
                    None,
                    Some(i),
                    "Linie, die aus nur einem Punkt besteht",
                ));
            }
        }
        (_, _) => {
            out.push(at.finding(
                Rule::WrongGeometry,
                None,
                Some(i),
                "Linien-Layer, aber keine Liniengeometrie",
            ));
            return;
        }
    }
    let system = match at.edition {
        Edition::V5_1 => "ETRS89 (1.2)",
        Edition::V6_0 => "WGS84 (2.2)",
    };
    if geometry.coords().any(|c| !c.x.is_finite() || !c.y.is_finite()) {
        out.push(at.finding(Rule::InvalidGeometry, None, Some(i), "Koordinate ist keine endliche Zahl"));
    } else if let Some(&c) = geometry.coords().find(|c| c.x.abs() > 180.0 || c.y.abs() > 90.0) {
        // Metres where degrees belong: the coordinate system the edition requires is not used.
        out.push(at.finding_at(
            Rule::OutsideGermany,
            i,
            c,
            format!("keine Längen- und Breitengrade (eher Meter): verlangt sind Grad in {system}"),
        ));
    } else if let Some(&c) = geometry.coords().find(|c| !geo::in_germany(**c)) {
        // Degrees, but not in Germany: a mistake or a handover across the border, which the text does not forbid.
        out.push(at.finding_at(Rule::OutsideGermany, i, c, "Koordinaten außerhalb Deutschlands").warning());
    }
}

/// Whether a line has at least two different positions.
fn has_length(part: &[Coord]) -> bool {
    part.first().is_some_and(|first| part.iter().any(|c| c != first))
}
