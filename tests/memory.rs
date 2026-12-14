//! Memory stays in proportion to the upload: an archive within its unpacked budget, GeoJSON streamed.
//!
//! One test in its own binary: the allocator counts every thread, so nothing else may run alongside.

// The counting allocator is the one place unsafe code is allowed.
#![allow(unsafe_code)]

mod common;

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

use common::zip_with;
use fibreplan::{Edition, Layer, Phase, Plan, Rule, check};

struct Counting;

static NOW: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let now = NOW.fetch_add(layout.size(), Relaxed) + layout.size();
        PEAK.fetch_max(now, Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        NOW.fetch_sub(layout.size(), Relaxed);
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// The most memory `f` holds at once beyond what was held before, and its result.
fn peak<T>(f: impl FnOnce() -> T) -> (usize, T) {
    let before = NOW.load(Relaxed);
    PEAK.store(before, Relaxed);
    let result = f();
    (PEAK.load(Relaxed) - before, result)
}

const MIB: usize = 1 << 20;

#[test]
fn memory_in_proportion_to_the_upload() {
    // An entry that unpacks to 64 MiB from a few kilobytes, read with a budget of 8 MiB: stopped at the claim.
    let zeros = vec![0u8; 64 * MIB];
    let bomb = miniz_oxide::deflate::compress_to_vec(&zeros, 9);
    drop(zeros);
    let archive = zip_with(&[("4.9 Leerrohre.geojson", &bomb, 8, (64 * MIB) as u32)]);
    let (used, plan) = peak(|| Plan::from_zip_with_budget(&archive, 8 * MIB).unwrap());
    assert!(used < 2 * 8 * MIB, "{} MiB for a budget of 8 MiB", used / MIB);
    let report = check(&plan, Edition::V6_0, Phase::FinalReport);
    let finding = report.findings.iter().find(|f| f.rule == Rule::Unreadable).unwrap();
    assert!(finding.message.to_string().contains("entpackt größer als 8 MiB"), "{report}");

    // Several entries, each within the budget, together over it: the budget is for the whole archive.
    let zeros = vec![0u8; 4 * MIB];
    let small = miniz_oxide::deflate::compress_to_vec(&zeros, 9);
    drop(zeros);
    let size = (4 * MIB) as u32;
    let archive = zip_with(&[
        ("4.2 Bauten und Netztechnik.geojson", &small, 8, size),
        ("4.6 Trassenbau.geojson", &small, 8, size),
        ("4.9 Leerrohre.geojson", &small, 8, size),
    ]);
    let (used, plan) = peak(|| Plan::from_zip_with_budget(&archive, 8 * MIB).unwrap());
    assert!(used < 2 * 8 * MIB, "{} MiB for a budget of 8 MiB", used / MIB);
    let report = check(&plan, Edition::V6_0, Phase::FinalReport);
    assert!(
        report.findings.iter().any(|f| f.message.to_string().contains("entpackt größer als 8 MiB")),
        "{report}"
    );

    // An entry that claims 1 MiB but unpacks to 64: stopped at the claim.
    let archive = zip_with(&[("4.9 Leerrohre.geojson", &bomb, 8, MIB as u32)]);
    let (used, plan) = peak(|| Plan::from_zip(&archive).unwrap());
    assert!(used < 4 * MIB, "{} MiB", used / MIB);
    assert!(
        check(&plan, Edition::V6_0, Phase::FinalReport).findings.iter().any(|f| f.rule == Rule::Unreadable)
    );

    // 20 MByte of GeoJSON, streamed: the layer costs less than three times the file.
    let mut json = String::from(r#"{"type":"FeatureCollection","features":["#);
    let mut i = 0;
    while json.len() < 20 * MIB {
        if i > 0 {
            json.push(',');
        }
        json.push_str(&format!(
            r#"{{"type":"Feature","properties":{{"lr_id":"LR-{i}","lr_art":5,"lr_sonst":null,"lr_anzahl":null,"anzahl":1,"lr_reserv":null,"zustand":2,"b_n_id":"BN-{i}"}},"geometry":{{"type":"LineString","coordinates":[[9.5,51.0],[9.501,51.001]]}}}}"#
        ));
        i += 1;
    }
    json.push_str("]}");
    let (used, layer) = peak(|| Layer::from_geojson("4.9 Leerrohre", json.as_bytes()).unwrap());
    assert_eq!(layer.features.len(), i);
    assert!(used < 3 * json.len(), "{} MiB for {} MiB of GeoJSON", used / MIB, json.len() / MIB);
}
