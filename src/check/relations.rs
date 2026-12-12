//! References between layers, cycles, and ids across submissions.

use std::collections::{BTreeMap, HashMap, HashSet};

use super::{At, Finding, Findings, Rule, id_key, integer};
use crate::plan::{Layer, Plan};
use crate::spec::{Edition, LayerKind};

use LayerKind::*;

/// A field that names an id of another layer: (layer, field, target layer).
const REFERENCES_5_1: &[(LayerKind, &str, LayerKind)] =
    &[(EndUsers, "id_netze", Facilities), (Facilities, "id_tech", Facilities)];

const REFERENCES_6_0: &[(LayerKind, &str, LayerKind)] = &[
    (FacilityLinks, "bn_id_auf", Facilities),
    (FacilityLinks, "bn_id_an", Facilities),
    (ResilientFacilities, "b_n_id", Facilities),
    (EndUsers, "b_n_id", Facilities),
    (EndUsers, "lr_id", Ducts),
    (TrenchConnections, "abschn_id", Trenches),
    (TrenchConnections, "verb_id", Connections),
    (TrenchDucts, "abschn_id", Trenches),
    (TrenchDucts, "lr_id", Ducts),
    (Ducts, "b_n_id", Facilities),
    (DuctNesting, "lr_id_aus", Ducts),
    (DuctNesting, "lr_id_inn", Ducts),
    (ConnectionDucts, "verb_id", Connections),
    (ConnectionDucts, "lr_id", Ducts),
    (SharedLaying, "abschn_id", Trenches),
    (Resilience, "b_n_id", Facilities),
    (Resilience, "endv_id", EndUsers),
];

/// A relation that must not lead in a circle: (layer, from field, to field). In 5.1 a facility names the one that
/// feeds it; in 6.0 the auxiliary tables hold the pairs.
const CYCLES_5_1: &[(LayerKind, &str, &str)] = &[(Facilities, "id", "id_tech")];
const CYCLES_6_0: &[(LayerKind, &str, &str)] =
    &[(FacilityLinks, "bn_id_an", "bn_id_auf"), (DuctNesting, "lr_id_inn", "lr_id_aus")];

fn noun(kind: LayerKind) -> &'static str {
    match kind {
        Facilities => "kein Objekt in Bauten und Netztechnik",
        Ducts => "kein Leerrohr",
        Trenches => "kein Trassenabschnitt",
        Connections => "keine Verbindung",
        EndUsers => "kein Endverbraucher",
        _ => "kein Objekt",
    }
}

pub(super) fn check(layers: &BTreeMap<LayerKind, &Layer>, edition: Edition, out: &mut Findings) {
    let (references, cycles) = match edition {
        Edition::V5_1 => (REFERENCES_5_1, CYCLES_5_1),
        Edition::V6_0 => (REFERENCES_6_0, CYCLES_6_0),
    };
    let mut targets: HashMap<LayerKind, HashSet<String>> = HashMap::new();
    for &(kind, field, target) in references {
        let (Some(&layer), Some(&target_layer)) = (layers.get(&kind), layers.get(&target)) else { continue };
        let Some(id_field) = target.id_field(edition) else { continue };
        let ids = targets.entry(target).or_insert_with(|| {
            let column = target_layer.column(id_field);
            target_layer.features.iter().filter_map(|f| id_key(f.at(column))).collect()
        });
        let at = At::new(layer, kind, edition);
        let column = layer.column(field);
        for (i, f) in layer.features.iter().enumerate() {
            let value = f.at(column);
            // -1: fed by no other equipment (5.1 id_tech).
            if integer(value) == Some(-1) && field == "id_tech" {
                continue;
            }
            let Some(key) = id_key(value) else { continue };
            if !ids.contains(&key) {
                let hint = if field == "id_tech" { " (ohne Mitversorgung: -1)" } else { "" };
                let finding = at.finding(
                    Rule::UnknownReference,
                    Some(field),
                    Some(i),
                    format!("{field} {key}: {} mit dieser {id_field}{hint}", noun(target)),
                );
                // 6.0 4.4 calls b_n_id the object's own id, not a reference (ERRATA): a warning only.
                out.push(if kind == ResilientFacilities { finding.warning() } else { finding });
            }
        }
    }
    for &(kind, from, to) in cycles {
        if let Some(&layer) = layers.get(&kind) {
            find_cycles(&At::new(layer, kind, edition), from, to, out);
        }
    }
    match edition {
        Edition::V5_1 => connection_points(layers, out),
        Edition::V6_0 => {
            not_assigned(layers, out);
            in_trench_and_duct(layers, out);
            not_in_project_area(layers, out);
        }
    }
}

/// 5.1: `id_netze` should name the HÜP/ApL, GF-Vt or GF-HVt the end user hangs on.
fn connection_points(layers: &BTreeMap<LayerKind, &Layer>, out: &mut Findings) {
    let (Some(&users), Some(&facilities)) = (layers.get(&EndUsers), layers.get(&Facilities)) else { return };
    let (id, art) = (facilities.column("id"), facilities.column("art"));
    let arts: HashMap<String, Option<i64>> =
        facilities.features.iter().filter_map(|f| Some((id_key(f.at(id))?, integer(f.at(art))))).collect();
    let at = At::new(users, EndUsers, Edition::V5_1);
    let column = users.column("id_netze");
    for (i, f) in users.features.iter().enumerate() {
        let Some(key) = id_key(f.at(column)) else { continue };
        match arts.get(&key) {
            None | Some(Some(12 | 14 | 16)) => {}
            Some(art) => out.push(at.finding(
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

/// Every row whose `from → to` edge lies on a cycle. Tarjan's algorithm without recursion: linear in rows, and a
/// chain of any length cannot overflow the stack.
fn find_cycles(at: &At<'_>, from: &str, to: &str, out: &mut Findings) {
    let (from_column, to_column) = (at.column(from), at.column(to));
    let mut nodes: HashMap<String, usize> = HashMap::new();
    let mut node = |key: String| {
        let next = nodes.len();
        *nodes.entry(key).or_insert(next)
    };
    let mut edges = Vec::new();
    for (i, f) in at.layer.features.iter().enumerate() {
        let (Some(a), Some(b)) = (id_key(f.at(from_column)), id_key(f.at(to_column))) else { continue };
        if integer(f.at(to_column)) == Some(-1) && to == "id_tech" {
            continue;
        }
        edges.push((node(a), node(b), i));
    }
    let mut adjacent = vec![Vec::new(); nodes.len()];
    for &(a, b, _) in &edges {
        adjacent[a].push(b);
    }
    let component = strongly_connected(&adjacent);
    let mut size = vec![0usize; adjacent.len()];
    for &c in &component {
        size[c] += 1;
    }
    for &(a, b, i) in &edges {
        if component[a] == component[b] && (a == b || size[component[a]] > 1) {
            // 6.0 asks for a direction "eindeutig" (2.5.3 Mitversorgung, 2.5.4 Einzug); 5.1 does not say it.
            let finding = match (at.edition, at.kind) {
                (Edition::V5_1, _) => at.finding(Rule::ReferenceCycle, Some(to), Some(i), format!("{to} führt im Kreis")).warning(),
                (_, FacilityLinks) => at.finding(
                    Rule::ReferenceCycle,
                    Some(to),
                    Some(i),
                    format!("{to} führt im Kreis: wer wen mitversorgt, ist eindeutig abzubilden (2.5.3)"),
                ),
                _ => at.finding(
                    Rule::ReferenceCycle,
                    Some(to),
                    Some(i),
                    format!("{to} führt im Kreis: welches Leerrohr in welches eingezogen ist, muss eindeutig sein (2.5.4)"),
                ),
            };
            out.push(finding);
        }
    }
}

/// The strongly connected component of each node.
fn strongly_connected(adjacent: &[Vec<usize>]) -> Vec<usize> {
    const UNSEEN: usize = usize::MAX;
    let n = adjacent.len();
    let (mut index, mut low, mut on_stack) = (vec![UNSEEN; n], vec![0; n], vec![false; n]);
    let mut component = vec![UNSEEN; n];
    let (mut stack, mut calls) = (Vec::new(), Vec::new());
    let (mut next, mut components) = (0, 0);
    for start in 0..n {
        if index[start] != UNSEEN {
            continue;
        }
        index[start] = next;
        low[start] = next;
        next += 1;
        stack.push(start);
        on_stack[start] = true;
        calls.push((start, 0));
        while let Some(&(v, edge)) = calls.last() {
            if let Some(&w) = adjacent[v].get(edge) {
                if let Some(top) = calls.last_mut() {
                    top.1 += 1;
                }
                if index[w] == UNSEEN {
                    index[w] = next;
                    low[w] = next;
                    next += 1;
                    stack.push(w);
                    on_stack[w] = true;
                    calls.push((w, 0));
                } else if on_stack[w] {
                    low[v] = low[v].min(index[w]);
                }
                continue;
            }
            calls.pop();
            if let Some(&(u, _)) = calls.last() {
                low[u] = low[u].min(low[v]);
            }
            if low[v] == index[v] {
                while let Some(w) = stack.pop() {
                    on_stack[w] = false;
                    component[w] = components;
                    if w == v {
                        break;
                    }
                }
                components += 1;
            }
        }
    }
    component
}

fn ids(layers: &BTreeMap<LayerKind, &Layer>, sources: &[(LayerKind, &str)]) -> Option<HashSet<String>> {
    let mut found = None;
    for &(kind, field) in sources {
        if let Some(layer) = layers.get(&kind) {
            let column = layer.column(field);
            found
                .get_or_insert_with(HashSet::new)
                .extend(layer.features.iter().filter_map(|f| id_key(f.at(column))));
        }
    }
    found
}

/// 6.0: a cable lies in a duct or directly in a trench; a duct in a trench or in another duct. The auxiliary tables
/// say where; a line none of them names is in the air.
fn not_assigned(layers: &BTreeMap<LayerKind, &Layer>, out: &mut Findings) {
    type Check = (LayerKind, &'static str, &'static [(LayerKind, &'static str)], &'static str);
    let checks: [Check; 2] = [
        (
            Connections,
            "verb_id",
            &[(ConnectionDucts, "verb_id"), (TrenchConnections, "verb_id")],
            "weder einem Leerrohr (Verbindung_Leerrohr) noch einem Trassenabschnitt (Trasse_Verbindung) zugeordnet",
        ),
        (
            Ducts,
            "lr_id",
            &[(TrenchDucts, "lr_id"), (DuctNesting, "lr_id_inn")],
            "weder einem Trassenabschnitt (Trasse_Leerrohr) noch einem äußeren Leerrohr (Leerrohr_Leerrohr) \
             zugeordnet",
        ),
    ];
    for (kind, field, sources, message) in checks {
        let (Some(&layer), Some(assigned)) = (layers.get(&kind), ids(layers, sources)) else { continue };
        let at = At::new(layer, kind, Edition::V6_0);
        let column = layer.column(field);
        for (i, f) in layer.features.iter().enumerate() {
            if id_key(f.at(column)).is_some_and(|id| !assigned.contains(&id)) {
                out.push(at.finding(Rule::NotAssigned, Some(field), Some(i), message));
            }
        }
    }
}

/// 6.0 2.5.4: Trasse_Verbindung "ist nicht für Kabel zu verwenden, die innerhalb eines Leerrohres geführt werden". A
/// cable may run partly in a duct and partly in the ground, so naming it in both tables is a warning.
fn in_trench_and_duct(layers: &BTreeMap<LayerKind, &Layer>, out: &mut Findings) {
    let (Some(&direct), Some(in_ducts)) =
        (layers.get(&TrenchConnections), ids(layers, &[(ConnectionDucts, "verb_id")]))
    else {
        return;
    };
    let at = At::new(direct, TrenchConnections, Edition::V6_0);
    let column = direct.column("verb_id");
    for (i, f) in direct.features.iter().enumerate() {
        if id_key(f.at(column)).is_some_and(|id| in_ducts.contains(&id)) {
            out.push(at.finding(
                Rule::CableInTrenchAndDuct,
                Some("verb_id"),
                Some(i),
                "Verbindung auch in Verbindung_Leerrohr: Trasse_Verbindung ist nicht für Kabel in einem Leerrohr zu \
                 verwenden (2.5.4)",
            ));
        }
    }
}

/// 6.0 4.2 and 4.5: the `uuid` of a HÜP/ApL and of an end user names an address of the project area.
fn not_in_project_area(layers: &BTreeMap<LayerKind, &Layer>, out: &mut Findings) {
    let Some(area) = ids(layers, &[(TenderArea, "uuid")]) else { return };
    for kind in [Facilities, EndUsers] {
        let Some(&layer) = layers.get(&kind) else { continue };
        let at = At::new(layer, kind, Edition::V6_0);
        let (uuid, art) = (layer.column("uuid"), layer.column("art"));
        for (i, f) in layer.features.iter().enumerate() {
            if kind == Facilities && integer(f.at(art)) != Some(16) {
                continue;
            }
            if let Some(id) = id_key(f.at(uuid))
                && !area.contains(&id)
            {
                out.push(at.finding(
                    Rule::NotInProjectArea,
                    Some("uuid"),
                    Some(i),
                    "keine Adresse im Projektgebiet nach Vergabeverfahren",
                ));
            }
        }
    }
}

/// Compares a plan with the previous submission: ids are kept for the same object across the phases (5.1 3.2, 6.0
/// 2.3 and 2.5.2).
///
/// Returns a [`Rule::IdGone`] warning for every id of the previous plan that the new plan no longer has, by layer. The
/// features named are those of the previous plan.
pub fn compare(previous: &Plan, plan: &Plan, edition: Edition) -> Vec<Finding> {
    let mut out = Findings::new();
    for &kind in edition.kinds() {
        let (Some(before), Some(after), Some(id_field)) =
            (previous.layer(edition, kind), plan.layer(edition, kind), kind.id_field(edition))
        else {
            continue;
        };
        let column = after.column(id_field);
        let now: HashSet<String> = after.features.iter().filter_map(|f| id_key(f.at(column))).collect();
        let at = At::new(before, kind, edition);
        let column = before.column(id_field);
        for (i, f) in before.features.iter().enumerate() {
            if id_key(f.at(column)).is_some_and(|id| !now.contains(&id)) {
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

#[cfg(test)]
mod tests {
    use super::strongly_connected;

    #[test]
    fn components() {
        // 0 → 1 → 2 → 0, 3 → 3, 4 → 0.
        let c = strongly_connected(&[vec![1], vec![2], vec![0], vec![3], vec![0]]);
        assert!(c[0] == c[1] && c[1] == c[2]);
        assert!(c[3] != c[0] && c[4] != c[0] && c[3] != c[4]);
    }

    #[test]
    fn a_long_chain_is_linear_and_flat() {
        let n = 1_000_000;
        let adjacent: Vec<Vec<usize>> =
            (0..n).map(|i| if i + 1 < n { vec![i + 1] } else { vec![] }).collect();
        let c = strongly_connected(&adjacent);
        assert_eq!(c.iter().collect::<std::collections::HashSet<_>>().len(), n);
    }
}
