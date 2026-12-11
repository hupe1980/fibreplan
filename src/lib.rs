//! Check network plans for the German federal broadband funding against the GIS-Nebenbestimmungen, edition 5.1.
//!
//! A funded network is documented as a set of layers: the addresses of the project area, the buildings and network
//! equipment, the end users, and the trenches, ducts and connections between them. This crate reads such a plan from a
//! ZIP of Shapefiles or from GeoJSON files and checks it for the phase it is submitted in.
//!
//! ```no_run
//! use fibreplan::{Phase, Plan, check};
//!
//! let bytes = std::fs::read("netzplan.zip")?;
//! let plan = Plan::from_zip(&bytes)?;
//! let report = check(&plan, Phase::Planning);
//! for finding in &report.findings {
//!     println!("{finding}");
//! }
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! The library reads bytes and does no I/O of its own, so it runs in a browser through WebAssembly as well.
//!
//! Findings use the terms of the GIS-Nebenbestimmungen, in German, as the people preparing a submission read them. A
//! report never says that a plan is accepted: that is for the authority to decide.

mod check;
mod geo;
mod plan;
mod read;
mod spec;

pub use check::{FeatureRef, Finding, Report, Rule, SAME_PLACE, Severity, check, compare};
pub use plan::{Coord, Crs, Feature, Geometry, Layer, MAX_SIZE, Plan, Value};
pub use spec::{Field, FieldType, LayerKind, Phase};

use std::fmt;

/// A file that cannot be read at all.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The bytes are not what the format says, with what was found.
    Format(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Format(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for Error {}
