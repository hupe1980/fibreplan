//! The fibreplan checker as WebAssembly, for the page that checks a plan in the browser.
//!
//! A plain C ABI with no imports: the module asks nothing of the page and cannot reach the network, so the plan
//! never leaves the browser. The page writes each file into memory from [`alloc`], adds it with [`add`] to the plan or
//! to the previous submission, and reads the report JSON that [`check`] returns, in German or English.
//!
//! | Export | Meaning |
//! |---|---|
//! | `alloc(len) -> ptr` | a buffer for a file name or a file |
//! | `dealloc(ptr, len)` | frees a buffer from `alloc` or a result of `check` |
//! | `reset()` | starts a new check: no plan, no previous submission |
//! | `head_len(name, name_len) -> u32` | how many bytes of the file to read: the head of a point cloud, mesh or photo; 0 for all of it |
//! | `add(slot, name, name_len, data, data_len, size: u64) -> u32` | slot 0 the plan, 1 the previous submission; `data` the file or its head, `size` its true size; 0 added, 1 unreadable (named in the next result) |
//! | `check(edition, phase, lang) -> u64` | `ptr << 32 \| len` of the report JSON, compared with the previous submission if one was added; edition 51 or 60, phase 1–4, lang 0 German or 1 English |
//! | `geojson() -> u64` | `ptr << 32 \| len` of the findings of the last `check` as GeoJSON, in its language |

#![deny(unsafe_code, clippy::undocumented_unsafe_blocks)]

use std::sync::Mutex;

use fibreplan::{Edition, Error, Lang, Phase, Plan, Report};

struct State {
    plan: Plan,
    previous: Option<Plan>,
    unreadable: Vec<Error>,
    last: Option<(Report, Lang)>,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

fn with_state<T>(f: impl FnOnce(&mut State) -> T) -> T {
    let mut guard = STATE.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    f(guard.get_or_insert_with(|| State {
        plan: Plan::new(),
        previous: None,
        unreadable: Vec::new(),
        last: None,
    }))
}

/// A buffer of `len` bytes for the page to write into.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn alloc(len: usize) -> *mut u8 {
    let mut buffer = vec![0u8; len].into_boxed_slice();
    let ptr = buffer.as_mut_ptr();
    std::mem::forget(buffer);
    ptr
}

/// Frees a buffer from [`alloc`] or a result of [`check`].
///
/// # Safety
///
/// `ptr` and `len` must come from one call of `alloc` or `check` and be freed once.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dealloc(ptr: *mut u8, len: usize) {
    if !ptr.is_null() {
        // SAFETY: the caller passes back a buffer this module leaked with exactly this length.
        drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)) });
    }
}

/// Starts a new check: the plan and the previous submission are dropped.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn reset() {
    with_state(|s| {
        s.plan = Plan::new();
        s.previous = None;
        s.unreadable.clear();
        s.last = None;
    });
}

/// How many bytes of the file to read, as [`Plan::head_len`]: 0 for the whole file.
///
/// # Safety
///
/// The range must be readable memory of this module, as written into a buffer from [`alloc`].
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn head_len(name: *const u8, name_len: usize) -> u32 {
    // SAFETY: the caller passes a buffer from `alloc` with its length.
    let name = String::from_utf8_lossy(unsafe { std::slice::from_raw_parts(name, name_len) });
    Plan::head_len(&name).map_or(0, |n| u32::try_from(n).unwrap_or(u32::MAX))
}

/// Adds a file, or its first [`head_len`] bytes and its true `size`, to the plan (slot 0) or to the previous
/// submission (slot 1): 0 when added, 1 when it cannot be read.
///
/// # Safety
///
/// Both ranges must be readable memory of this module, as written into buffers from [`alloc`].
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn add(
    slot: u32,
    name: *const u8,
    name_len: usize,
    data: *const u8,
    data_len: usize,
    size: u64,
) -> u32 {
    // SAFETY: the caller passes buffers from `alloc` with their lengths.
    let (name, data) =
        unsafe { (std::slice::from_raw_parts(name, name_len), std::slice::from_raw_parts(data, data_len)) };
    add_file(slot, &String::from_utf8_lossy(name), data, size)
}

/// [`add`] without the pointers.
pub fn add_file(slot: u32, name: &str, data: &[u8], size: u64) -> u32 {
    with_state(|s| {
        let plan = if slot == 1 { s.previous.get_or_insert_with(Plan::new) } else { &mut s.plan };
        match plan.add_head(name, data, size.max(data.len() as u64)) {
            Ok(()) => 0,
            Err(e) => {
                s.unreadable.push(e);
                1
            }
        }
    })
}

/// Checks the plan and returns the report JSON as `ptr << 32 | len`; free it with [`dealloc`].
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn check(edition: u32, phase: u32, lang: u32) -> u64 {
    give(report(edition, phase, lang))
}

/// The findings of the last [`check`] as GeoJSON, `ptr << 32 | len`; free it with [`dealloc`].
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn geojson() -> u64 {
    give(findings())
}

/// The findings of the last check as GeoJSON; an empty collection before one.
pub fn findings() -> String {
    with_state(|s| s.last.as_ref().map(|(report, lang)| report.to_geojson(*lang)))
        .unwrap_or_else(|| r#"{"type":"FeatureCollection","features":[]}"#.to_string())
}

/// Hands a string to the page as `ptr << 32 | len`.
fn give(text: String) -> u64 {
    let len = text.len();
    let ptr = Box::into_raw(text.into_bytes().into_boxed_slice()) as *mut u8;
    ((ptr as usize as u64) << 32) | len as u64
}

/// The report JSON, or `{"error": …}` for arguments out of range or files that could not be read.
pub fn report(edition: u32, phase: u32, lang: u32) -> String {
    let edition = match edition {
        51 => Edition::V5_1,
        60 => Edition::V6_0,
        _ => return error("edition must be 51 or 60"),
    };
    let Some(phase) = u8::try_from(phase).ok().and_then(Phase::from_number) else {
        return error("phase must be 1 to 4");
    };
    let lang = match lang {
        0 => Lang::De,
        1 => Lang::En,
        _ => return error("lang must be 0 (de) or 1 (en)"),
    };
    with_state(|s| {
        if !s.unreadable.is_empty() {
            let texts: Vec<String> = s.unreadable.iter().map(|e| e.text(lang)).collect();
            return error(&texts.join("; "));
        }
        let mut report = fibreplan::check(&s.plan, edition, phase);
        if let Some(previous) = &s.previous {
            report.extend(fibreplan::compare(previous, &s.plan, edition));
        }
        let json = report.to_json(lang);
        s.last = Some((report, lang));
        json
    })
}

fn error(message: &str) -> String {
    let mut out = String::from("{\"error\":");
    out.push_str(&escape(message));
    out.push('}');
    out
}

fn escape(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn head_len_of(name: &str) -> u32 {
        #[allow(unsafe_code)]
        // SAFETY: a live slice of the name.
        unsafe {
            head_len(name.as_ptr(), name.len())
        }
    }

    /// One test, as the state is shared.
    #[test]
    fn exports() {
        assert_eq!(report(52, 4, 0), r#"{"error":"edition must be 51 or 60"}"#);
        assert_eq!(report(60, 9, 0), r#"{"error":"phase must be 1 to 4"}"#);
        assert_eq!(report(60, 4, 7), r#"{"error":"lang must be 0 (de) or 1 (en)"}"#);
        assert_eq!(escape("a\"\n"), r#""a\"\u000a""#);
        reset();
        assert_eq!(findings(), r#"{"type":"FeatureCollection","features":[]}"#);
        assert!(report(60, 3, 1).contains(r#""key":"FileMissing.pointCloud""#));

        // A previous submission is compared on every check until a reset (SR-007).
        let layer = |ids: &[&str]| {
            let features: Vec<String> = ids
                .iter()
                .enumerate()
                .map(|(i, id)| {
                    format!(
                        r#"{{"type":"Feature","properties":{{"b_n_id":"{id}"}},"geometry":{{"type":"Point","coordinates":[9.5,{}]}}}}"#,
                        51.0 + i as f64 * 0.001
                    )
                })
                .collect();
            format!(r#"{{"type":"FeatureCollection","features":[{}]}}"#, features.join(","))
        };
        let name = "4.2 Bauten und Netztechnik.geojson";
        let (before, now) = (layer(&["BN-1", "BN-2"]), layer(&["BN-1"]));
        reset();
        assert_eq!(add_file(0, name, now.as_bytes(), now.len() as u64), 0);
        assert_eq!(add_file(1, name, before.as_bytes(), before.len() as u64), 0);
        for _ in 0..2 {
            assert!(report(60, 4, 1).contains(r#""key":"IdGone""#), "compared on every check");
        }
        reset();
        assert_eq!(add_file(0, name, now.as_bytes(), now.len() as u64), 0);
        assert!(!report(60, 4, 1).contains("IdGone"), "gone after a reset");

        // Heads: a point cloud is read from its first bytes and its true size, a GeoJSON whole.
        assert_eq!(head_len_of("scan.laz"), 1 << 20);
        assert_eq!(head_len_of("plan.geojson"), 0);
        reset();
        assert_eq!(add_file(0, "scan.las", b"not a point cloud", 3 << 30), 0);
        assert!(report(60, 3, 0).contains("Unreadable.notLas"));
        reset();
    }
}
