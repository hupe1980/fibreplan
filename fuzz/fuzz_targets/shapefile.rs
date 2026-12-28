#![no_main]
//! Any bytes as the parts of a Shapefile: the first two bytes say where the SHP ends and the DBF begins. Read
//! both as loose parts and as a layer.

use fibreplan::{Edition, Layer, Phase, Plan, check};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((split, rest)) = data.split_first_chunk::<2>() else { return };
    let split = usize::from(u16::from_le_bytes(*split)).min(rest.len());
    let (shp, dbf) = rest.split_at(split);
    // Loose, in an order the first bit picks.
    let mut parts = [("a/3.2.2.2 Leerrohre.shp", shp), ("a/3.2.2.2 Leerrohre.dbf", dbf)];
    if split & 1 == 1 {
        parts.reverse();
    }
    let mut plan = Plan::new();
    if parts.iter().all(|(name, bytes)| plan.add(name, bytes).is_ok()) {
        let _ = check(&plan, Edition::V5_1, Phase::FinalReport).to_string();
    }
    if let Ok(layer) = Layer::from_shapefile("3.2.2.2 Leerrohre", shp, dbf, None, Some(b"1252")) {
        let mut plan = Plan::new();
        plan.push(layer);
        let _ = check(&plan, Edition::V5_1, Phase::FinalReport).to_string();
    }
});
