//! The fibreplan checker as WebAssembly, for the page that checks a plan in the browser.
//!
//! A plain C ABI with no imports: the module asks nothing of the page and cannot reach the network, so the plan
//! never leaves the browser. The page writes each file into memory from [`alloc`], adds it with [`add`], and reads the
//! report JSON that [`check`] returns, in German or English.
//!
//! | Export | Meaning |
//! |---|---|
//! | `alloc(len) -> ptr` | a buffer for a file name or a file |
//! | `dealloc(ptr, len)` | frees a buffer from `alloc` or a result of `check` |
//! | `reset()` | starts a new plan |
//! | `add(name, name_len, data, data_len) -> u32` | 0 added, 1 not a ZIP or GeoJSON (named in the next result) |
//! | `check(edition, phase, lang) -> u64` | `ptr << 32 \| len` of the report JSON; edition 51 or 60, phase 1–4, lang 0 German or 1 English |
//! | `geojson() -> u64` | `ptr << 32 \| len` of the findings of the last `check` as GeoJSON, in its language |

#![allow(unsafe_code)]

use std::sync::Mutex;

use fibreplan::{Edition, Error, Lang, Phase, Plan, Report};

struct State {
    plan: Plan,
    unreadable: Vec<Error>,
    last: Option<(Report, Lang)>,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

fn with_state<T>(f: impl FnOnce(&mut State) -> T) -> T {
    let mut guard = STATE.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    f(guard.get_or_insert_with(|| State { plan: Plan::new(), unreadable: Vec::new(), last: None }))
}

/// A buffer of `len` bytes for the page to write into.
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
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dealloc(ptr: *mut u8, len: usize) {
    if !ptr.is_null() {
        // SAFETY: the caller passes back a buffer this module leaked with exactly this length.
        drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)) });
    }
}

/// Starts a new plan.
#[unsafe(no_mangle)]
pub extern "C" fn reset() {
    with_state(|s| {
        s.plan = Plan::new();
        s.unreadable.clear();
        s.last = None;
    });
}

/// Adds a file to the plan: 0 when added, 1 when it is neither a ZIP nor GeoJSON.
///
/// # Safety
///
/// Both ranges must be readable memory of this module, as written into buffers from [`alloc`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn add(name: *const u8, name_len: usize, data: *const u8, data_len: usize) -> u32 {
    // SAFETY: the caller passes buffers from `alloc` with their lengths.
    let (name, data) =
        unsafe { (std::slice::from_raw_parts(name, name_len), std::slice::from_raw_parts(data, data_len)) };
    let name = String::from_utf8_lossy(name);
    with_state(|s| match s.plan.add(&name, data) {
        Ok(()) => 0,
        Err(e) => {
            s.unreadable.push(e);
            1
        }
    })
}

/// Checks the plan and returns the report JSON as `ptr << 32 | len`; free it with [`dealloc`].
#[unsafe(no_mangle)]
pub extern "C" fn check(edition: u32, phase: u32, lang: u32) -> u64 {
    give(report(edition, phase, lang))
}

/// The findings of the last [`check`] as GeoJSON, `ptr << 32 | len`; free it with [`dealloc`].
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
        let report = fibreplan::check(&s.plan, edition, phase);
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

    #[test]
    fn arguments_out_of_range() {
        assert_eq!(report(52, 4, 0), r#"{"error":"edition must be 51 or 60"}"#);
        assert_eq!(report(60, 9, 0), r#"{"error":"phase must be 1 to 4"}"#);
        assert_eq!(report(60, 4, 7), r#"{"error":"lang must be 0 (de) or 1 (en)"}"#);
        assert!(report(60, 3, 1).contains(r#""key":"NoPlanInPhase.construction""#));
        assert!(report(60, 3, 1).contains("digital construction supervision"));
        assert_eq!(findings(), r#"{"type":"FeatureCollection","features":[]}"#);
        assert_eq!(escape("a\"\n"), r#""a\"\u000a""#);
    }
}
