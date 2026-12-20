//! Check network plans for the German federal broadband funding against the GIS-Nebenbestimmungen, editions 5.1
//! and 6.0.
//!
//! A funded network is documented as a set of layers: the addresses of the project area, the buildings and network
//! equipment, the end users, and the trenches, ducts and connections between them. This crate reads such a plan from a
//! ZIP of Shapefiles or GeoJSON files, from GeoJSON files, or from the CSV address list of 5.1 phase 1, and checks it
//! for the edition and phase it is submitted under. In 6.0 phase 3 the plan is the delivery of the digital construction
//! supervision: point clouds, trajectory, mesh and photos are read from their first [`Plan::head_len`] bytes with
//! [`Plan::add_head`]. [`compare`] follows ids from the previous submission.
//!
//! ```no_run
//! use fibreplan::{Edition, Lang, Phase, Plan, check};
//!
//! let bytes = std::fs::read("netzplan.zip")?;
//! let plan = Plan::from_zip(&bytes)?;
//! let report = check(&plan, Edition::V6_0, Phase::FinalReport);
//! print!("{report}"); // German, errors first
//! print!("{}", report.display(Lang::En)); // English; layer and field names stay German
//! let json = report.to_json(Lang::En); // each finding with key, values and message
//! let points = report.to_geojson(Lang::De); // the findings as points, to lay over the plan in a GIS
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! The library reads bytes and does no I/O of its own, so it runs in a browser through WebAssembly as well. Input of
//! any shape is a finding or an [`Error`], never a panic, and memory stays in proportion to the upload: an archive
//! unpacks to at most 1 GiB, GeoJSON is streamed.
//!
//! A finding is a [`Rule`], a [`Severity`], where it applies, and a [`Message`]: a stable [`Key`] with typed values,
//! rendered in German, the authoritative wording of the GIS-Nebenbestimmungen, or in English, which keeps their
//! names. An error ([`Severity::Error`]) cites a rule of the text; a warning ([`Severity::Warning`]) is something
//! reviewers ask about. Each object a finding names carries its position ([`FeatureRef::position`]). A report never
//! says that a plan is accepted: that is for the authority to decide.

#![forbid(unsafe_code)]

mod check;
mod delivery;
mod geo;
mod plan;
mod read;
mod spec;

pub use check::{
    Arg, Counts, FeatureRef, Finding, Key, Lang, Message, Report, Rule, SAME_PLACE, Severity, Term, check,
    compare,
};
pub use plan::{Coord, Crs, Feature, Format, Geometry, Layer, Plan, Value};
pub use spec::{Edition, Field, FieldType, LayerKind, Need, Phase, Shape};

use std::fmt;

/// A file that cannot be read at all.
#[derive(Clone, Debug, PartialEq)]
pub struct Error {
    /// The file, as named when it was added.
    pub file: Option<String>,
    /// What is wrong: a key under `Unreadable.` with its values.
    pub message: Message,
}

impl Error {
    pub(crate) fn new(key: Key) -> Error {
        Error { file: None, message: Message::new(key) }
    }

    pub(crate) fn from(message: Message) -> Error {
        Error { file: None, message }
    }

    /// Names the file, unless a file is named already.
    pub(crate) fn in_file(mut self, name: &str) -> Error {
        self.file.get_or_insert_with(|| name.to_string());
        self
    }

    /// The error in a language: `file: text`.
    pub fn text(&self, lang: Lang) -> String {
        match &self.file {
            Some(file) => format!("{file}: {}", self.message.text(lang)),
            None => self.message.text(lang),
        }
    }
}

/// German.
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text(Lang::De))
    }
}

impl std::error::Error for Error {}
