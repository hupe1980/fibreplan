//! The Python package `fibreplan`: files come in as bytes, the report goes out as text, JSON and GeoJSON.
//! `python/fibreplan` opens the files and turns the JSON into typed findings. Every refusal is `fibreplan.Error`, a
//! `ValueError`.

use std::sync::{Mutex, MutexGuard, PoisonError};

use fibreplan::{Edition, Lang, Phase};
use pyo3::create_exception;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::pybacked::PyBackedBytes;

create_exception!(fibreplan, Error, PyValueError, "A file that cannot be read, or a value out of range.");

fn refuse(message: impl Into<String>) -> PyErr {
    Error::new_err(message.into())
}

/// The files of a plan or of the previous submission, read one after another.
#[pyclass(frozen, module = "fibreplan._native")]
struct Plan(Mutex<fibreplan::Plan>);

impl Plan {
    fn lock(&self) -> MutexGuard<'_, fibreplan::Plan> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[pymethods]
impl Plan {
    #[new]
    fn new() -> Plan {
        Plan(Mutex::new(fibreplan::Plan::new()))
    }

    /// Adds a file: its name, its content or the first `head_len(name)` bytes, and its true size.
    fn add(&self, py: Python<'_>, name: &str, head: PyBackedBytes, size: u64, lang: &str) -> PyResult<()> {
        let lang: Lang = lang.parse().map_err(refuse)?;
        py.detach(|| self.lock().add_head(name, &head, size).map_err(|e| e.text(lang))).map_err(refuse)
    }
}

/// How many bytes of a file to read; `None` for all of it.
#[pyfunction]
fn head_len(name: &str) -> Option<usize> {
    fibreplan::Plan::head_len(name)
}

/// The report as JSON, text and GeoJSON.
#[pyfunction]
fn check(
    py: Python<'_>,
    plan: &Plan,
    before: Option<&Plan>,
    edition: &str,
    phase: u8,
    lang: &str,
) -> PyResult<(String, String, String)> {
    let edition: Edition = edition.parse().map_err(refuse)?;
    let phase = Phase::from_number(phase).ok_or_else(|| refuse(format!("unknown phase {phase}: 1 to 4")))?;
    let lang: Lang = lang.parse().map_err(refuse)?;
    Ok(py.detach(|| {
        let mut report = fibreplan::check(&plan.lock(), edition, phase);
        if let Some(before) = before {
            // Copied out first: two locks at once could wait for each other.
            let previous = before.lock().clone();
            report.extend(fibreplan::compare(&previous, &plan.lock(), edition));
        }
        (report.to_json(lang), report.display(lang).to_string(), report.to_geojson(lang))
    }))
}

#[pymodule(gil_used = false)]
fn _native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("Error", m.py().get_type::<Error>())?;
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    m.add_class::<Plan>()?;
    m.add_function(wrap_pyfunction!(head_len, m)?)?;
    m.add_function(wrap_pyfunction!(check, m)?)
}
