//! The delivery of the digital construction supervision (dBÜ, 6.0 2.4): what each file says, kept as a summary.
//!
//! Point clouds and meshes run to gigabytes; their first bytes say what the text asks. So a delivery keeps no bytes,
//! only the header of each point cloud, the statistics of each trajectory, the names a mesh and its materials refer
//! to, and whether each photo has a time and a position.

use crate::check::{Finding, Key, Message};
use crate::plan::Coord;
use crate::read::{csv, exif, las, obj};

/// The kind of a dBÜ file, by its extension.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    PointCloud,
    Mesh,
    Material,
    Image,
}

impl Kind {
    pub(crate) fn of(name: &str) -> Option<Kind> {
        let ext = name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase())?;
        Some(match ext.as_str() {
            "las" | "laz" => Kind::PointCloud,
            "obj" => Kind::Mesh,
            "mtl" => Kind::Material,
            "jpg" | "jpeg" | "jpe" | "png" | "tif" | "tiff" | "heic" | "heif" | "webp" | "gif" | "bmp" => {
                Kind::Image
            }
            _ => return None,
        })
    }

    /// How many bytes of such a file are read; `None`: all of it.
    pub(crate) fn head_len(self) -> Option<usize> {
        match self {
            Kind::PointCloud | Kind::Mesh => Some(1 << 20),
            Kind::Image => Some(256 << 10),
            Kind::Material => None,
        }
    }
}

/// A photo or a texture: the delivery's images. A texture is an image an MTL names.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Image {
    pub(crate) file: String,
    pub(crate) size: u64,
    pub(crate) exif: exif::Photo,
}

/// A trajectory's columns and the statistics of its rows.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Trajectory {
    pub(crate) file: String,
    /// The groups of required content not found, in the words of 2.4.2.
    pub(crate) missing: Vec<&'static str>,
    /// Rows per second of time stamp, when the time advances.
    pub(crate) rate: Option<f64>,
    /// Gaps over 0.4 s and over twice the usual step: line, seconds after the first time stamp, length. A trajectory
    /// recorded too slowly throughout has a low rate, not gaps.
    pub(crate) gaps: Vec<(usize, f64, f64)>,
    /// Lines where the time stamp runs backwards.
    pub(crate) backwards: Vec<usize>,
    /// The first line whose position is no UTM coordinate in Germany.
    pub(crate) not_utm: Option<usize>,
    /// The straight distance from the first to the last position, in metres.
    pub(crate) chord: Option<f64>,
    /// The length of the path through every position, in metres.
    pub(crate) path: f64,
}

/// What a delivery's files say.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Delivery {
    pub(crate) point_clouds: Vec<(String, las::Header)>,
    pub(crate) trajectories: Vec<Trajectory>,
    /// Each OBJ with the MTL files it names.
    pub(crate) meshes: Vec<(String, Vec<String>)>,
    /// Each MTL with the textures it names.
    pub(crate) materials: Vec<(String, Vec<String>)>,
    pub(crate) images: Vec<Image>,
    /// Files that cannot be read.
    pub(crate) notes: Vec<Finding>,
}

impl Delivery {
    /// Every file of the delivery, by name.
    pub(crate) fn files(&self) -> Vec<String> {
        let mut out: Vec<String> = self.point_clouds.iter().map(|(f, _)| f.clone()).collect();
        out.extend(self.trajectories.iter().map(|t| t.file.clone()));
        out.extend(self.meshes.iter().map(|(f, _)| f.clone()));
        out.extend(self.materials.iter().map(|(f, _)| f.clone()));
        out.extend(self.images.iter().map(|i| i.file.clone()));
        out.extend(self.notes.iter().filter_map(|n| n.layer.clone()));
        out
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.files().is_empty()
    }

    /// Adds a point cloud, mesh, material or image from its first bytes and its size.
    pub(crate) fn add(&mut self, kind: Kind, file: &str, head: &[u8], size: u64) {
        let file = file.to_string();
        match kind {
            Kind::PointCloud => match las::read(head) {
                Ok(header) => self.point_clouds.push((file, header)),
                Err(e) => self.note(&file, e.message),
            },
            Kind::Mesh => self.meshes.push((file, obj::materials(head))),
            Kind::Material => self.materials.push((file, obj::textures(head))),
            Kind::Image => self.images.push(Image { file, size, exif: exif::read(head) }),
        }
    }

    pub(crate) fn add_trajectory(&mut self, file: &str, table: &csv::Table) {
        self.trajectories.push(trajectory(file, table));
    }

    pub(crate) fn note(&mut self, file: &str, message: Message) {
        let mut finding = Finding::new(message);
        finding.layer = Some(file.to_string());
        self.notes.push(finding);
    }
}

/// A column name without case, units in brackets, and anything but letters and digits: `GPS_Seconds [s]` →
/// `gpsseconds`.
fn normal(name: &str) -> String {
    name.split(['[', '('])
        .next()
        .unwrap_or("")
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect::<String>()
        .to_ascii_lowercase()
}

const TIME: &[&str] =
    &["gpsseconds", "gpstime", "gpssec", "gpsweekseconds", "timestamp", "time", "t", "zeitstempel"];
const EAST: &[&str] = &["lon", "x", "easting", "east", "e", "rechtswert", "utmeast"];
const NORTH: &[&str] = &["lat", "y", "northing", "north", "n", "hochwert", "utmnorth"];
const UP: &[&str] = &["alt", "z", "height", "h", "altitude", "hoehe", "elevation"];
const QUATERNIONS: [[&str; 4]; 4] = [
    ["qw", "qx", "qy", "qz"],
    ["q0", "q1", "q2", "q3"],
    ["quatw", "quatx", "quaty", "quatz"],
    ["quaternionw", "quaternionx", "quaterniony", "quaternionz"],
];

/// A trajectory's statistics (6.0 2.4.2): required columns, recording rate, gaps, and the UTM positions.
pub(crate) fn trajectory(file: &str, table: &csv::Table) -> Trajectory {
    let names: Vec<String> = table.header.iter().map(|h| normal(h)).collect();
    let find = |wanted: &[&str]| names.iter().position(|n| wanted.contains(&n.as_str()));
    let has = |n: &str| names.iter().any(|c| c == n);
    let (time, east, north, up) = (find(TIME), find(EAST), find(NORTH), find(UP));
    let mut missing = Vec::new();
    if east.is_none() || north.is_none() || up.is_none() {
        missing.push("Position (lon, lat, alt)");
    }
    if time.is_none() {
        missing.push("Zeitstempel (gps_seconds)");
    }
    let euler = ["roll", "pitch", "yaw", "heading"].iter().all(|n| has(n));
    if !euler && !QUATERNIONS.iter().any(|q| q.iter().all(|n| has(n))) {
        missing.push("Orientierung (roll, pitch, yaw, heading)");
    }
    for (column, label) in [
        ("positioningmode", "positioningMode"),
        ("solutiontype", "solutionType"),
        ("satellitesrover", "satellitesRover"),
        ("satellitesvalid", "satellitesValid"),
    ] {
        if !has(column) {
            missing.push(label);
        }
    }
    if !names.iter().any(|n| n.contains("dop")) {
        missing.push("DOP");
    }

    let mut t = Trajectory { file: file.to_string(), missing, ..Trajectory::default() };
    let cell = |row: &[String], i: Option<usize>| i.and_then(|i| row.get(i)).and_then(|c| csv::number(c));
    let (mut first, mut previous): (Option<f64>, Option<f64>) = (None, None);
    let (mut count, mut last) = (0usize, 0.0);
    let mut steps = Vec::with_capacity(table.rows.len());
    let (mut start, mut end): (Option<Coord>, Option<Coord>) = (None, None);
    for (line, row) in &table.rows {
        if let Some(now) = cell(row, time) {
            let t0 = *first.get_or_insert(now);
            if let Some(before) = previous {
                if now < before {
                    t.backwards.push(*line);
                } else {
                    steps.push(now - before);
                    if now - before > 0.4 {
                        t.gaps.push((*line, before - t0, now - before));
                    }
                }
            }
            previous = Some(now);
            count += 1;
            last = now;
        }
        if let (Some(e), Some(n)) = (cell(row, east), cell(row, north)) {
            match utm(e, n) {
                Some(c) => {
                    if let Some(p) = end {
                        t.path += ((c.x - p.x).powi(2) + (c.y - p.y).powi(2)).sqrt();
                    }
                    start.get_or_insert(c);
                    end = Some(c);
                }
                None => {
                    t.not_utm.get_or_insert(*line);
                }
            }
        }
    }
    if !t.gaps.is_empty() {
        let middle = steps.len() / 2;
        let usual = *steps.select_nth_unstable_by(middle, f64::total_cmp).1;
        t.gaps.retain(|&(_, _, gap)| gap > 2.0 * usual);
    }
    if let Some(t0) = first
        && count > 1
        && last > t0
    {
        t.rate = Some((count - 1) as f64 / (last - t0));
    }
    if let (Some(a), Some(b)) = (start, end) {
        t.chord = Some(((b.x - a.x).powi(2) + (b.y - a.y).powi(2)).sqrt());
    }
    t
}

/// A UTM position in Germany in metres (zone 32 or 33), with or without the zone number in front of the easting
/// (`32500000.0`); `None` when the numbers are no such position, such as degrees.
fn utm(east: f64, north: f64) -> Option<Coord> {
    let east = match east {
        e if (32_000_000.0..34_000_000.0).contains(&e) => e % 1_000_000.0,
        e => e,
    };
    ((200_000.0..=900_000.0).contains(&east) && (5_200_000.0..=6_150_000.0).contains(&north))
        .then_some(Coord { x: east, y: north })
}

/// The key a missing kind of file gives.
pub(crate) const REQUIRED: [Key; 5] = [
    Key::FileMissingPointCloud,
    Key::FileMissingTrajectory,
    Key::FileMissingMesh,
    Key::FileMissingPhotos,
    Key::FileMissingVectorData,
];

#[cfg(test)]
mod tests {
    use super::*;

    fn table(text: &str) -> csv::Table {
        csv::table(text.as_bytes()).unwrap()
    }

    #[test]
    fn a_trajectory_at_5_hz() {
        let mut text = String::from(
            "gps_seconds [s];lon;lat;alt;roll;pitch;yaw;heading;positioningMode;solutionType;satellitesRover;satellitesValid;PDOP\n",
        );
        for i in 0..201 {
            let (time, east) = (1000.0 + f64::from(i) * 0.2, 32_500_000 + i / 5);
            text.push_str(&format!("{time};{east},0;5650000,0;200;0;0;0;0;1;4;20;18;1,2\n"));
        }
        let t = trajectory("t.csv", &table(&text));
        assert!(t.missing.is_empty(), "{:?}", t.missing);
        assert!((t.rate.unwrap() - 5.0).abs() < 1e-9);
        assert!(t.gaps.is_empty() && t.backwards.is_empty() && t.not_utm.is_none());
        assert!((t.chord.unwrap() - 40.0).abs() < 1e-9 && (t.path - 40.0).abs() < 1e-9);
    }

    #[test]
    fn missing_columns_gaps_and_degrees() {
        let t = trajectory(
            "t.csv",
            &table(
                "time,x,y,z,qw,qx,qy,qz\n0,9.5,51.0,0,1,0,0,0\n0.2,9.5,51.0,0,1,0,0,0\n1.2,9.5,51.0,0,1,0,0,0\n1.4,9.5,51.0,0,1,0,0,0\n0.5,9.5,51,0,1,0,0,0\n",
            ),
        );
        assert_eq!(
            t.missing,
            ["positioningMode", "solutionType", "satellitesRover", "satellitesValid", "DOP"]
        );
        assert_eq!(t.gaps, [(4, 0.2, 1.0)]);
        assert_eq!(t.backwards, [6]);
        assert_eq!(t.not_utm, Some(2));
        let t = trajectory("t.csv", &table("a;b\n1;2\n"));
        assert_eq!(t.missing.len(), 8);
    }

    #[test]
    fn kinds() {
        assert_eq!(Kind::of("Scan 1.LAZ"), Some(Kind::PointCloud));
        assert_eq!(Kind::of("a.heic"), Some(Kind::Image));
        assert_eq!(Kind::of("a.geojson"), None);
        assert_eq!(Kind::of("noext"), None);
    }
}
