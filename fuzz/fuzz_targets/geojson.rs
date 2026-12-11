#![no_main]
//! Any bytes as a GeoJSON layer.

use fibreplan::{Edition, Phase, Plan, check};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let mut plan = Plan::new();
    if plan.add_geojson("4.9 Leerrohre.geojson", data).is_ok() {
        for edition in Edition::ALL {
            let _ = check(&plan, edition, Phase::FinalReport).to_string();
        }
    }
});
