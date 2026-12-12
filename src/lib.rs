//! Check network plans for the German federal broadband funding against the GIS-Nebenbestimmungen, editions 5.1
//! and 6.0.
//!
//! A funded network is documented as a set of layers: the addresses of the project area, the buildings and network
//! equipment, the end users, and the trenches, ducts and connections between them. This crate reads such a plan from a
//! ZIP of Shapefiles or GeoJSON files, or from GeoJSON files, and checks it for the edition and phase it is submitted
//! under.
//!
//! ```no_run
//! use fibreplan::{Edition, Phase, Plan, check};
//!
//! let bytes = std::fs::read("netzplan.zip")?;
//! let plan = Plan::from_zip(&bytes)?;
//! let report = check(&plan, Edition::V6_0, Phase::FinalReport);
//! print!("{report}"); // German, errors first
//! let json = report.to_json(); // or any serde serialiser
//! let points = report.to_geojson(); // the findings as points, to lay over the plan in a GIS
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! The library reads bytes and does no I/O of its own, so it runs in a browser through WebAssembly as well. Input of
//! any shape is a finding or an [`Error`], never a panic, and memory stays in proportion to the upload: an archive
//! unpacks to at most 1 GiB, GeoJSON is streamed.
//!
//! Findings use the terms of the GIS-Nebenbestimmungen, in German, as the people preparing a submission read them. An
//! error ([`Severity::Error`]) cites a rule of the text; a warning ([`Severity::Warning`]) is something reviewers ask
//! about. Each object a finding names carries its position ([`FeatureRef::position`]), so findings can be found in
//! a GIS and findings of several layers at one place grouped. A report never says that a plan is accepted: that is
//! for the authority to decide.

#![forbid(unsafe_code)]

mod check;
mod geo;
mod plan;
mod read;
mod spec;

pub use check::{FeatureRef, Finding, Report, Rule, SAME_PLACE, Severity, check, compare};
pub use plan::{Coord, Crs, Feature, Format, Geometry, Layer, Plan, Value};
pub use spec::{Edition, Field, FieldType, LayerKind, Need, Phase, Shape};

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
