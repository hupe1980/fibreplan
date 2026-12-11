//! The checks and their findings.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt;

use crate::geo::{self, Grid};
use crate::plan::{Coord, Crs, Feature, Geometry, Layer, Plan, Value};
use crate::spec::{FieldType, LayerKind, OTHER, Phase};

/// How far apart two positions may be, in metres, and still count as the same place: a line end and a point, or two
/// points at one site.
pub const SAME_PLACE: f64 = 2.0;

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
    /// The submission is larger than 200 MByte.
    TooLarge,
    /// The archive holds a file that is not part of a layer.
    ExtraFile,
    /// A Shapefile lacks one of SHP, SHX, DBF and PRJ.
    PartMissing,
    /// A layer cannot be read.
    Unreadable,
    /// A layer states another coordinate system than ETRS89 (EPSG:4258).
    WrongCrs,
    /// A layer states no coordinate system. Warning.
    CrsNotStated,
    /// Positions outside Germany: usually metres where degrees belong.
    OutsideGermany,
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
    /// A value of the wrong type, such as text in an integer field.
    WrongType,
    /// A value the field does not allow.
    ValueNotAllowed,
    /// "Sonstige" without the explanation that must go with it.
    ExplanationMissing,
    /// An id given twice in a layer.
    DuplicateId,
    /// `id_netze` or `id_tech` names an id that Bauten und Netztechnik does not have.
    UnknownReference,
    /// `id_netze` names something other than an HÜP/ApL, GF-Vt or GF-HVt. Warning.
    UnexpectedReference,
    /// `id_tech` leads in a circle.
    ReferenceCycle,
    /// A feature without geometry.
    NoGeometry,
    /// A line in a point layer or the other way round.
    WrongGeometry,
    /// An invalid geometry, such as a line of one point.
    InvalidGeometry,
    /// `lae_kabel` is shorter than the line drawn.
    CableTooShort,
    /// `lae_lr` is shorter than the line drawn times `anzahl`. Warning.
    DuctTooShort,
    /// More reserve than there is: `lr_reserv` or `f_a_reserv`.
    ReserveTooLarge,
    /// A line end that touches neither a point of Bauten und Netztechnik nor another line of its layer. Warning.
    LooseEnd,
    /// A network distributor without a housing (art 30) at the same place. Warning.
    HousingMissing,
    /// An id of the previous submission is gone. Warning.
    IdGone,
}

impl Rule {
    /// The severity of findings of this rule.
    pub fn severity(self) -> Severity {
        match self {
            Rule::CrsNotStated
            | Rule::UnknownLayer
            | Rule::FieldEmpty
            | Rule::UnexpectedReference
            | Rule::DuctTooShort
            | Rule::LooseEnd
            | Rule::HousingMissing
            | Rule::IdGone => Severity::Warning,
            _ => Severity::Error,
        }
    }
}

/// A feature a finding names.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FeatureRef {
    /// The position in the layer, counted from 0.
    pub index: usize,
    /// The value of the layer's id field (`id` or `uuid`), if it has one.
    pub id: Option<String>,
}

impl fmt::Display for FeatureRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Objekt {}", self.index + 1)?;
        if let Some(id) = &self.id {
            write!(f, " (id {id})")?;
        }
        Ok(())
    }
}

/// One finding: a rule, where it applies, and the features it applies to.
#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    /// What the finding is about.
    pub rule: Rule,
    /// The layer, as recognised.
    pub kind: Option<LayerKind>,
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
        Finding { rule, kind: None, layer: None, field: None, features: Vec::new(), message: message.into() }
    }

    /// The severity of the finding's rule.
    pub fn severity(&self) -> Severity {
        self.rule.severity()
    }
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.severity())?;
        match (&self.kind, &self.layer) {
            (Some(kind), Some(name)) if name != &kind.to_string() => write!(f, " in {kind} ({name})")?,
            (Some(kind), _) => write!(f, " in {kind}")?,
            (None, Some(name)) => write!(f, " in {name}")?,
            (None, None) => {}
        }
        if let Some(field) = &self.field {
            write!(f, ", {field}")?;
        }
        write!(f, ": {}", self.message)?;
        const SHOWN: usize = 5;
        for (i, feature) in self.features.iter().take(SHOWN).enumerate() {
            f.write_str(if i == 0 { " – " } else { ", " })?;
            write!(f, "{feature}")?;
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
    /// The phase checked for.
    pub phase: Phase,
    /// The findings: first about the files, then by layer.
    pub findings: Vec<Finding>,
}

impl Report {
    /// The findings with [`Severity::Error`].
    pub fn errors(&self) -> impl Iterator<Item = &Finding> {
        self.findings.iter().filter(|f| f.severity() == Severity::Error)
    }

    /// The findings with [`Severity::Warning`].
    pub fn warnings(&self) -> impl Iterator<Item = &Finding> {
        self.findings.iter().filter(|f| f.severity() == Severity::Warning)
    }

    /// Whether any finding is an error.
    pub fn has_errors(&self) -> bool {
        self.errors().next().is_some()
    }
}

impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let errors = self.errors().count();
        let warnings = self.findings.len() - errors;
        writeln!(f, "{}: {errors} Fehler, {warnings} Hinweise", self.phase)?;
        for finding in &self.findings {
            writeln!(f, "{finding}")?;
        }
        Ok(())
    }
}

/// Merges findings that differ only in their features.
#[derive(Default)]
struct Findings {
    list: Vec<Finding>,
    index: HashMap<(Rule, Option<String>, Option<String>, String), usize>,
}

impl Findings {
    fn push(&mut self, finding: Finding) {
        let key = (finding.rule, finding.layer.clone(), finding.field.clone(), finding.message.clone());
        match self.index.get(&key) {
            Some(&i) => self.list[i].features.extend(finding.features),
            None => {
                self.index.insert(key, self.list.len());
                self.list.push(finding);
            }
        }
    }
}

/// Where a finding goes: a layer, and maybe a feature and a field.
struct At<'a> {
    layer: &'a Layer,
    kind: LayerKind,
}

impl At<'_> {
    fn finding(
        &self,
        rule: Rule,
        field: Option<&str>,
        feature: Option<usize>,
        message: impl Into<String>,
    ) -> Finding {
        Finding {
            rule,
            kind: Some(self.kind),
            layer: Some(self.layer.name.clone()),
            field: field.map(str::to_string),
            features: feature.map(|i| feature_ref(self.layer, self.kind, i)).into_iter().collect(),
            message: message.into(),
        }
    }
}

fn feature_ref(layer: &Layer, kind: LayerKind, index: usize) -> FeatureRef {
    let id =
        kind.id_field().map(|f| layer.features[index].get(f)).filter(|v| !v.is_empty()).map(|v| match v {
            Value::Text(t) => t.trim().to_string(),
            other => other.to_string(),
        });
    FeatureRef { index, id }
}

/// A whole number, also from a number field with decimals such as `12.00`.
fn integer(value: &Value) -> Option<i64> {
    match value {
        Value::Integer(i) => Some(*i),
        Value::Float(f) if f.fract() == 0.0 && f.abs() < 9e15 => Some(*f as i64),
        _ => None,
    }
}

/// Checks a plan for a phase against edition 5.1 of the GIS-Nebenbestimmungen.
///
/// The report never says that a plan is accepted: the plan is reviewed by the authority. It lists what breaks a rule
/// of the GIS-Nebenbestimmungen ([`Severity::Error`]) and what reviewers commonly ask about ([`Severity::Warning`]).
pub fn check(plan: &Plan, phase: Phase) -> Report {
    let mut out = Findings::default();
    for note in &plan.notes {
        out.push(note.clone());
    }
    let mut layers: BTreeMap<LayerKind, &Layer> = BTreeMap::new();
    for layer in &plan.layers {
        let Some(kind) = layer.kind else {
            let mut finding =
                Finding::new(Rule::UnknownLayer, "keinem Layer der GIS-Nebenbestimmungen zuzuordnen");
            finding.layer = Some(layer.name.clone());
            out.push(finding);
            continue;
        };
        let at = At { layer, kind };
        if layers.contains_key(&kind) {
            out.push(at.finding(Rule::DuplicateLayer, None, None, "Layer mehrfach vorhanden"));
            continue;
        }
        layers.insert(kind, layer);
        check_layer(&at, phase, &mut out);
    }
    for kind in LayerKind::ALL {
        if kind.required_in(phase) && !layers.contains_key(&kind) {
            let mut finding = Finding::new(Rule::LayerMissing, format!("für die {phase} einzureichen"));
            finding.kind = Some(kind);
            out.push(finding);
        }
    }
    check_network(&layers, &mut out);
    Report { phase, findings: out.list }
}

fn check_layer(at: &At<'_>, phase: Phase, out: &mut Findings) {
    let (layer, kind) = (at.layer, at.kind);
    match &layer.crs {
        Crs::Etrs89 => {}
        Crs::Other(name) => out.push(at.finding(
            Rule::WrongCrs,
            None,
            None,
            format!("Koordinatenreferenzsystem {name}, verlangt ist ETRS89 (EPSG:4258)"),
        )),
        Crs::Unknown => {
            out.push(at.finding(Rule::CrsNotStated, None, None, "kein Koordinatenreferenzsystem angegeben"))
        }
    }
    let required: Vec<_> = kind.fields().iter().filter(|f| f.required_in(phase)).collect();
    for field in &required {
        if !layer.fields.iter().any(|f| f == field.name) {
            out.push(at.finding(
                Rule::FieldMissing,
                Some(field.name),
                None,
                format!("Pflichtfeld für die {phase}"),
            ));
        }
    }

    let mut ids: HashMap<String, (usize, bool)> = HashMap::new();
    for (i, feature) in layer.features.iter().enumerate() {
        check_geometry(at, i, feature, out);
        for field in kind.fields() {
            let value = feature.get(field.name);
            if value.is_empty() {
                let present = layer.fields.iter().any(|f| f == field.name);
                if present && field.required_in(phase) && !field.conditional {
                    out.push(at.finding(
                        Rule::FieldEmpty,
                        Some(field.name),
                        Some(i),
                        "Pflichtfeld leer: nur in Ausnahmefällen zulässig",
                    ));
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
                FieldType::Text => {}
            }
        }
        for &(k, field, other, explanation) in OTHER {
            if k == kind && integer(feature.get(field)) == Some(other) && feature.get(explanation).is_empty()
            {
                out.push(at.finding(
                    Rule::ExplanationMissing,
                    Some(explanation),
                    Some(i),
                    format!("bei {field} {other} (Sonstige) ist anzugeben, worum es sich handelt"),
                ));
            }
        }
        if let Some(id_field) = kind.id_field() {
            let value = feature.get(id_field);
            if !value.is_empty() {
                let key = id_key(value).unwrap_or_default();
                let message = format!("{id_field} {key} mehrfach vergeben");
                match ids.get_mut(&key) {
                    Some((first, seen)) => {
                        if !*seen {
                            out.push(at.finding(
                                Rule::DuplicateId,
                                Some(id_field),
                                Some(*first),
                                message.clone(),
                            ));
                            *seen = true;
                        }
                        out.push(at.finding(Rule::DuplicateId, Some(id_field), Some(i), message));
                    }
                    None => {
                        ids.insert(key, (i, false));
                    }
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
    match (at.kind.is_point_layer(), geometry) {
        (true, Geometry::Points(points)) if points.len() == 1 => {}
        (true, Geometry::Points(points)) if points.is_empty() => {
            out.push(at.finding(Rule::InvalidGeometry, None, Some(i), "Punkt ohne Koordinaten"));
            return;
        }
        (true, Geometry::Points(_)) => {
            out.push(at.finding(Rule::WrongGeometry, None, Some(i), "mehrere Punkte in einem Objekt"));
        }
        (true, _) => {
            out.push(at.finding(
                Rule::WrongGeometry,
                None,
                Some(i),
                "Punkt-Layer, aber keine Punktgeometrie",
            ));
            return;
        }
        (false, Geometry::Lines(parts)) => {
            if parts.is_empty() || parts.iter().any(|part| !has_length(part)) {
                out.push(at.finding(
                    Rule::InvalidGeometry,
                    None,
                    Some(i),
                    "Linie, die aus nur einem Punkt besteht",
                ));
            }
        }
        (false, _) => {
            out.push(at.finding(
                Rule::WrongGeometry,
                None,
                Some(i),
                "Linien-Layer, aber keine Liniengeometrie",
            ));
            return;
        }
    }
    if geometry.coords().any(|c| !c.x.is_finite() || !c.y.is_finite()) {
        out.push(at.finding(Rule::InvalidGeometry, None, Some(i), "Koordinate ist keine endliche Zahl"));
    } else if geometry.coords().any(|c| !geo::in_germany(*c)) {
        out.push(at.finding(
            Rule::OutsideGermany,
            None,
            Some(i),
            "Koordinaten außerhalb Deutschlands: verlangt sind Längen- und Breitengrade in ETRS89",
        ));
    }
}

/// Whether a line has at least two different positions.
fn has_length(part: &[Coord]) -> bool {
    part.first().is_some_and(|first| part.iter().any(|c| c != first))
}

/// The single point of a feature, if it has one.
fn point(feature: &Feature) -> Option<Coord> {
    match &feature.geometry {
        Some(Geometry::Points(points)) if points.len() == 1 && geo::in_germany(points[0]) => Some(points[0]),
        _ => None,
    }
}

fn lines(feature: &Feature) -> &[Vec<Coord>] {
    match &feature.geometry {
        Some(Geometry::Lines(parts)) if parts.iter().flatten().all(|c| geo::in_germany(*c)) => parts,
        _ => &[],
    }
}

fn check_network(layers: &BTreeMap<LayerKind, &Layer>, out: &mut Findings) {
    let facilities = layers.get(&LayerKind::Facilities).copied();
    // id → (index, art)
    let mut by_id: HashMap<i64, (usize, Option<i64>)> = HashMap::new();
    let mut sites: Grid<Option<i64>> = Grid::new();
    if let Some(layer) = facilities {
        for (i, f) in layer.features.iter().enumerate() {
            let art = integer(f.get("art"));
            if let Some(id) = integer(f.get("id")) {
                by_id.entry(id).or_insert((i, art));
            }
            if let Some(c) = point(f) {
                sites.insert(c, art);
            }
        }
        check_feeds(layer, &by_id, out);
        let at = At { layer, kind: LayerKind::Facilities };
        for (i, f) in layer.features.iter().enumerate() {
            let (Some(11..=14), Some(c)) = (integer(f.get("art")), point(f)) else { continue };
            if !sites.near(c, SAME_PLACE).any(|a| *a == Some(30)) {
                out.push(at.finding(
                    Rule::HousingMissing,
                    Some("art"),
                    Some(i),
                    "Netzverteiler ohne Gehäuse (art 30) am selben Standort",
                ));
            }
        }
    }

    if let (Some(layer), Some(_)) = (layers.get(&LayerKind::EndUsers), facilities) {
        let at = At { layer, kind: LayerKind::EndUsers };
        for (i, f) in layer.features.iter().enumerate() {
            let Some(target) = integer(f.get("id_netze")) else { continue };
            match by_id.get(&target) {
                None => out.push(at.finding(
                    Rule::UnknownReference,
                    Some("id_netze"),
                    Some(i),
                    format!("id_netze {target}: keine Netztechnik mit dieser id"),
                )),
                Some((_, Some(12 | 14 | 16))) => {}
                Some((_, art)) => out.push(at.finding(
                    Rule::UnexpectedReference,
                    Some("id_netze"),
                    Some(i),
                    format!(
                        "id_netze verweist auf art {}, erwartet ist HÜP/ApL (16), GF-Vt (14) oder GF-HVt (12)",
                        art.map_or("leer".into(), |a| a.to_string())
                    ),
                )),
            }
        }
    }

    if let Some(layer) = layers.get(&LayerKind::Connections) {
        let at = At { layer, kind: LayerKind::Connections };
        for (i, f) in layer.features.iter().enumerate() {
            let drawn: f64 = lines(f).iter().map(|l| geo::length(l)).sum();
            if integer(f.get("verb_art")) != Some(4)
                && let Some(given) = f.get("lae_kabel").as_number()
                && given < drawn * 0.99 - 1.0
            {
                out.push(at.finding(
                    Rule::CableTooShort,
                    Some("lae_kabel"),
                    Some(i),
                    format!("{given} m, kürzer als die Linie mit {drawn:.1} m"),
                ));
            }
            if let (Some(all), Some(reserve)) = (integer(f.get("anzahl_f_a")), integer(f.get("f_a_reserv")))
                && reserve > all
            {
                out.push(at.finding(
                    Rule::ReserveTooLarge,
                    Some("f_a_reserv"),
                    Some(i),
                    format!("Reserve {reserve} größer als anzahl_f_a {all}"),
                ));
            }
        }
    }

    if let Some(layer) = layers.get(&LayerKind::Ducts) {
        let at = At { layer, kind: LayerKind::Ducts };
        for (i, f) in layer.features.iter().enumerate() {
            let drawn: f64 = lines(f).iter().map(|l| geo::length(l)).sum();
            let bundles = integer(f.get("anzahl")).unwrap_or(1).max(1);
            if let Some(given) = f.get("lae_lr").as_number() {
                let expected = drawn * bundles as f64;
                if given < expected * 0.99 - 1.0 {
                    out.push(at.finding(
                        Rule::DuctTooShort,
                        Some("lae_lr"),
                        Some(i),
                        format!("{given} m, die Linie mit {drawn:.1} m mal anzahl {bundles} ergibt {expected:.1} m"),
                    ));
                }
            }
            if let (Some(per), Some(reserve)) = (integer(f.get("lr_anzahl")), integer(f.get("lr_reserv"))) {
                let all = per.saturating_mul(bundles);
                if reserve > all {
                    out.push(at.finding(
                        Rule::ReserveTooLarge,
                        Some("lr_reserv"),
                        Some(i),
                        format!("Reserve {reserve} größer als lr_anzahl mal anzahl ({all})"),
                    ));
                }
            }
        }
    }

    if facilities.is_some() {
        for kind in [LayerKind::Trenches, LayerKind::Ducts, LayerKind::Connections] {
            if let Some(layer) = layers.get(&kind) {
                loose_ends(&At { layer, kind }, &sites, out);
            }
        }
    }
}

/// `id_tech` names the network equipment that feeds this one: an id of the layer, or -1.
fn check_feeds(layer: &Layer, by_id: &HashMap<i64, (usize, Option<i64>)>, out: &mut Findings) {
    let at = At { layer, kind: LayerKind::Facilities };
    let feeds = |f: &Feature| integer(f.get("id_tech")).filter(|&t| t != -1);
    let mut in_cycle = BTreeSet::new();
    for (i, f) in layer.features.iter().enumerate() {
        let Some(target) = feeds(f) else { continue };
        if !by_id.contains_key(&target) {
            out.push(at.finding(
                Rule::UnknownReference,
                Some("id_tech"),
                Some(i),
                format!("id_tech {target}: keine Netztechnik mit dieser id (ohne Mitversorgung: -1)"),
            ));
            continue;
        }
        if in_cycle.contains(&i) {
            continue;
        }
        // Follow the chain; it must end within as many steps as there are features.
        let mut seen = vec![i];
        let mut next = Some(target);
        while let Some(t) = next {
            let Some(&(j, _)) = by_id.get(&t) else { break };
            if seen.contains(&j) {
                let start = seen.iter().position(|&s| s == j).unwrap_or(0);
                let cycle: BTreeSet<usize> = seen[start..].iter().copied().collect();
                if cycle.contains(&i) {
                    for &k in &cycle {
                        in_cycle.insert(k);
                        out.push(at.finding(
                            Rule::ReferenceCycle,
                            Some("id_tech"),
                            Some(k),
                            "id_tech führt im Kreis",
                        ));
                    }
                }
                break;
            }
            seen.push(j);
            next = feeds(&layer.features[j]);
        }
    }
}

fn loose_ends(at: &At<'_>, sites: &Grid<Option<i64>>, out: &mut Findings) {
    let mut vertices: Grid<usize> = Grid::new();
    for (i, f) in at.layer.features.iter().enumerate() {
        for c in lines(f).iter().flatten() {
            vertices.insert(*c, i);
        }
    }
    for (i, f) in at.layer.features.iter().enumerate() {
        let ends = lines(f).iter().filter_map(|part| Some([*part.first()?, *part.last()?])).flatten();
        let mut loose = false;
        for end in ends {
            let at_site = sites.near(end, SAME_PLACE).next().is_some();
            let at_line = vertices.near(end, SAME_PLACE).any(|&j| j != i);
            loose |= !at_site && !at_line;
        }
        if loose {
            out.push(at.finding(
                Rule::LooseEnd,
                None,
                Some(i),
                "Linienende ohne Punkt aus Bauten und Netztechnik und ohne Anschluss an eine andere Linie",
            ));
        }
    }
}

/// Compares a plan with the previous submission: ids should stay the same across the phases.
///
/// Returns a [`Rule::IdGone`] warning for every id of the previous plan that the new plan no longer has, by layer. The
/// features named are those of the previous plan.
pub fn compare(previous: &Plan, plan: &Plan) -> Vec<Finding> {
    let mut out = Findings::default();
    for kind in LayerKind::ALL {
        let (Some(before), Some(after), Some(id_field)) =
            (previous.layer(kind), plan.layer(kind), kind.id_field())
        else {
            continue;
        };
        let now: BTreeSet<String> = after.features.iter().filter_map(|f| id_key(f.get(id_field))).collect();
        let at = At { layer: before, kind };
        for (i, f) in before.features.iter().enumerate() {
            if let Some(id) = id_key(f.get(id_field))
                && !now.contains(&id)
            {
                out.push(at.finding(
                    Rule::IdGone,
                    Some(id_field),
                    Some(i),
                    "in der vorigen Einreichung vorhanden, jetzt nicht mehr",
                ));
            }
        }
    }
    out.list
}

fn id_key(value: &Value) -> Option<String> {
    if value.is_empty() {
        return None;
    }
    Some(match value {
        Value::Text(t) => t.trim().to_string(),
        other => integer(other).map_or_else(|| other.to_string(), |v| v.to_string()),
    })
}
