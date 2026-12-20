#![no_main]
//! Any bytes as a file of the dBÜ delivery or as a CSV: point cloud header, photo EXIF, mesh and material, trajectory,
//! address list. The first byte chooses the kind; the rest is the file's head, its claimed size anything.

use fibreplan::{Edition, Phase, Plan, check};
use libfuzzer_sys::fuzz_target;

const NAMES: [&str; 6] = ["scan.laz", "photo.jpg", "scan.obj", "scan.mtl", "trajectory.csv", "adressen.csv"];

fuzz_target!(|data: &[u8]| {
    let Some((&choice, head)) = data.split_first() else { return };
    let name = NAMES[usize::from(choice) % NAMES.len()];
    let mut plan = Plan::new();
    let size = u64::from(choice) << 30 | head.len() as u64;
    if plan.add_head(name, head, size).is_ok() {
        let _ = check(&plan, Edition::V6_0, Phase::InterimReport).to_string();
        let _ = check(&plan, Edition::V5_1, Phase::MarketSurvey).to_string();
    }
});
