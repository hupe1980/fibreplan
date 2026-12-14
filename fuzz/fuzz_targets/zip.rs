#![no_main]
//! Any bytes as a ZIP archive, checked against both editions in every phase.

use fibreplan::{Edition, Phase, Plan, check};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    // A small budget, so an archive that unpacks to much is stopped, not run out of memory on.
    if let Ok(plan) = Plan::from_zip_with_budget(data, 16 << 20) {
        for edition in Edition::ALL {
            for phase in Phase::ALL {
                let report = check(&plan, edition, phase);
                let _ = report.to_string();
                let _ = report.to_json(fibreplan::Lang::En);
                let _ = report.to_geojson(fibreplan::Lang::De);
            }
        }
    }
});
