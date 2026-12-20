//! The counts a reviewer compares with the financial plan: addresses of the project area, end users, HÜP/ApL; and in
//! 6.0, the addresses of the project area that no HÜP/ApL names by `uuid`.

use std::collections::{BTreeMap, HashSet};

use super::{At, Findings, Lang, Message, id_key, integer};
use crate::plan::Layer;
use crate::spec::{Edition, LayerKind, Phase};

/// How many addresses, end users and HÜP/ApL a plan shows; `None` where the plan lacks the layer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    /// Addresses in Projektgebiet nach Markterkundungsverfahren (5.1 3.1.1).
    pub survey_area: Option<usize>,
    /// Addresses in Projektgebiet nach Vergabeverfahren.
    pub tender_area: Option<usize>,
    /// Objects in Endverbraucher.
    pub end_users: Option<usize>,
    /// HÜP/ApL (`art` 16) in Bauten und Netztechnik.
    pub connection_points: Option<usize>,
}

impl Counts {
    /// The counts as one line, such as "Mengen: Projektgebiet nach Vergabeverfahren 12 Adressen, Endverbraucher 14,
    /// HÜP/ApL 12"; `None` when the plan has none of the layers.
    pub fn line(&self, lang: Lang) -> Option<String> {
        let (title, addresses) = match lang {
            Lang::De => ("Mengen", "Adressen"),
            Lang::En => ("Counts", "addresses"),
        };
        let parts: Vec<String> = [
            (LayerKind::SurveyArea, self.survey_area, true),
            (LayerKind::TenderArea, self.tender_area, true),
            (LayerKind::EndUsers, self.end_users, false),
        ]
        .into_iter()
        .filter_map(|(kind, n, address)| {
            n.map(|n| {
                if address {
                    format!("{} {n} {addresses}", kind.title())
                } else {
                    format!("{} {n}", kind.title())
                }
            })
        })
        .chain(self.connection_points.map(|n| format!("HÜP/ApL {n}")))
        .collect();
        (!parts.is_empty()).then(|| format!("{title}: {}", parts.join(", ")))
    }
}

pub(super) fn counts(layers: &BTreeMap<LayerKind, &Layer>) -> Counts {
    let n = |kind: LayerKind| layers.get(&kind).map(|l| l.features.len());
    let connection_points = layers.get(&LayerKind::Facilities).map(|l| {
        let art = l.column("art");
        l.features.iter().filter(|f| integer(f.at(art)) == Some(16)).count()
    });
    Counts {
        survey_area: n(LayerKind::SurveyArea),
        tender_area: n(LayerKind::TenderArea),
        end_users: n(LayerKind::EndUsers),
        connection_points,
    }
}

/// 6.0 links each HÜP/ApL to its address by `uuid` (2.5.3): in the plan (phase 2) and the final report (phase 4),
/// an address of the project area that no HÜP/ApL names is a warning.
pub(super) fn without_connection_point(
    layers: &BTreeMap<LayerKind, &Layer>,
    edition: Edition,
    phase: Phase,
    out: &mut Findings,
) {
    if edition != Edition::V6_0 || !matches!(phase, Phase::Planning | Phase::FinalReport) {
        return;
    }
    let (Some(area), Some(facilities)) =
        (layers.get(&LayerKind::TenderArea), layers.get(&LayerKind::Facilities))
    else {
        return;
    };
    let (art, uuid) = (facilities.column("art"), facilities.column("uuid"));
    if uuid.is_none() {
        return;
    }
    let named: HashSet<String> = facilities
        .features
        .iter()
        .filter(|f| integer(f.at(art)) == Some(16))
        .filter_map(|f| id_key(f.at(uuid)))
        .collect();
    let at = At::new(area, LayerKind::TenderArea, edition);
    let column = area.column("uuid");
    for (i, f) in area.features.iter().enumerate() {
        if id_key(f.at(column)).is_some_and(|id| !named.contains(&id)) {
            out.push(at.finding(Some("uuid"), Some(i), Message::new(super::Key::NoConnectionPoint)));
        }
    }
}
