//! The delivery of the digital construction supervision (dBÜ) in phase 3 of 6.0 (2.3.3, 2.4): required files, the
//! point cloud's header, the trajectory, the mesh's references, the photos, and the vector data.
//!
//! A finding is as sure as the file: an error where a file states or lacks what 2.4 requires, a warning where the text
//! describes only roughly ("ca. alle zwei Meter", "soweit vom Sensorsystem unterstützt") or fibreplan estimates (a
//! scan's length from the trajectory's path). The positional accuracy itself is the surveyor's: only the stated value
//! is compared.

use std::collections::HashSet;

use super::{Arg, FeatureRef, Finding, Findings, Key, Message};
use crate::delivery::{Delivery, Image};
use crate::geo;
use crate::plan::{Geometry, Layer};
use crate::read::las::{Horizontal, Vertical};

/// Point formats with GPS time and with RGB (LAS 1.4, table 7 ff.).
const GPS_TIME: [u8; 9] = [1, 3, 4, 5, 6, 7, 8, 9, 10];
const RGB: [u8; 6] = [2, 3, 5, 7, 8, 10];

/// The most a photo may be: 10 MByte (2.4.2); the TKU interface takes 10 MiB, the larger reading.
const PHOTO_LIMIT: u64 = 10 << 20;

/// How many of a trajectory's gaps or backward steps are named.
const SHOWN: usize = 5;

fn about(file: &str, message: Message) -> Finding {
    let mut finding = Finding::new(message);
    finding.layer = Some(file.to_string());
    finding
}

fn key(name: &str) -> String {
    name.to_lowercase()
}

/// Checks a delivery and the GeoJSON files that are no layer of the network plan, its vector data.
pub(super) fn check(d: &Delivery, vector: &[&Layer], out: &mut Findings) {
    for note in &d.notes {
        out.push(note.clone());
    }
    let mut files: HashSet<String> = d.files().iter().map(|f| key(f)).collect();
    files.extend(vector.iter().map(|l| key(&l.name)));
    let textures: HashSet<String> = d.materials.iter().flat_map(|(_, t)| t.iter().map(|t| key(t))).collect();
    let photos: Vec<&Image> = d.images.iter().filter(|i| !textures.contains(&key(&i.file))).collect();
    let unreadable = |ext: &[&str]| {
        d.notes.iter().filter_map(|n| n.layer.as_deref()).any(|f| ext.iter().any(|e| key(f).ends_with(e)))
    };

    let present = [
        !d.point_clouds.is_empty() || unreadable(&[".las", ".laz"]),
        !d.trajectories.is_empty(),
        !d.meshes.is_empty(),
        !photos.is_empty(),
        !vector.is_empty(),
    ];
    for (present, key) in present.into_iter().zip(crate::delivery::REQUIRED) {
        if !present {
            out.push(Finding::new(Message::new(key)));
        }
    }

    for (file, mtls) in &d.meshes {
        if mtls.is_empty() {
            out.push(about(file, Message::new(Key::FileMissingNoMaterial)));
        }
        for mtl in mtls.iter().filter(|m| !files.contains(&key(m))) {
            out.push(about(file, Message::new(Key::FileMissingMaterial).text_value("file", mtl)));
        }
    }
    for (file, textures) in &d.materials {
        for texture in textures.iter().filter(|t| !files.contains(&key(t))) {
            out.push(about(file, Message::new(Key::FileMissingTexture).text_value("file", texture)));
        }
    }

    for (file, h) in &d.point_clouds {
        let format = i64::from(h.format);
        if !GPS_TIME.contains(&h.format) {
            out.push(about(file, Message::new(Key::PointCloudFieldGpsTime).int("format", format)));
        }
        if !RGB.contains(&h.format) {
            out.push(about(file, Message::new(Key::PointCloudFieldRgb).int("format", format)));
        }
        if !h.confidence {
            out.push(about(file, Message::new(Key::PointCloudFieldConfidence)).warning());
        }
        match &h.horizontal {
            Horizontal::Utm => {
                // In metres, the extent bounds the scan from above: under 2 m, the scan is shorter.
                if let Some((dx, dy)) = h.extent
                    && dx.max(dy) < 2.0
                {
                    let extent = Arg::Metres(dx.max(dy));
                    out.push(about(file, Message::new(Key::ScanLengthTooShort).with("extent", extent)));
                }
            }
            Horizontal::Other(name) => {
                out.push(about(file, Message::new(Key::WrongCrsPointCloud).text_value("crs", name)))
            }
            Horizontal::Unstated => out.push(about(file, Message::new(Key::CrsNotStatedPointCloud))),
            Horizontal::NotRead => out.push(about(file, Message::new(Key::CheckSkippedCrs)).warning()),
        }
        match &h.vertical {
            Vertical::Dhhn2016 => {}
            Vertical::Other(name) => {
                out.push(about(file, Message::new(Key::HeightSystem).text_value("system", name)))
            }
            Vertical::Unstated => out.push(about(file, Message::new(Key::HeightSystemNotStated)).warning()),
        }
    }

    let mut path = 0.0;
    for t in &d.trajectories {
        for group in &t.missing {
            let mut finding = about(&t.file, Message::new(Key::FieldMissingTrajectory));
            finding.field = Some((*group).to_string());
            out.push(finding);
        }
        if let Some(rate) = t.rate
            && rate < 5.0
        {
            let rate = Arg::Number((rate * 10.0).round() / 10.0);
            out.push(about(&t.file, Message::new(Key::RecordingRate).with("rate", rate)));
        }
        for &(line, time, gap) in t.gaps.iter().take(SHOWN) {
            let message = Message::new(Key::RecordingRateGap)
                .with("gap", Arg::Number((gap * 100.0).round() / 100.0))
                .with("time", Arg::Number((time * 100.0).round() / 100.0))
                .int("row", line);
            out.push_group(about(&t.file, message).warning());
        }
        for &line in t.backwards.iter().take(SHOWN) {
            out.push_group(
                about(&t.file, Message::new(Key::RecordingRateBackwards).int("row", line)).warning(),
            );
        }
        if let Some(line) = t.not_utm {
            out.push(about(&t.file, Message::new(Key::WrongCrsTrajectory).int("row", line)));
        }
        if let Some(chord) = t.chord {
            // The straight distance bounds the scan from below: over 100 m, the scan is longer.
            if chord > 100.0 {
                out.push(about(
                    &t.file,
                    Message::new(Key::ScanLengthTooLong).with("distance", Arg::Metres(chord)),
                ));
            } else if t.path > 100.0 {
                let message = Message::new(Key::ScanLengthPath)
                    .with("path", Arg::Metres(t.path))
                    .with("distance", Arg::Metres(chord));
                out.push(about(&t.file, message).warning());
            }
        }
        path += t.path;
    }

    for photo in &photos {
        let file = &photo.file;
        if !photo.exif.jpeg {
            out.push(about(file, Message::new(Key::WrongFormatPhoto)));
            continue;
        }
        if photo.size > PHOTO_LIMIT {
            let mbyte = (photo.size as f64 / f64::from(1 << 20) * 10.0).round() / 10.0;
            out.push(about(file, Message::new(Key::TooLargePhoto).with("size", Arg::Number(mbyte))));
        }
        if !photo.exif.time {
            out.push(about(file, Message::new(Key::ExifMissingTime)));
        }
        match photo.exif.position {
            None => out.push(about(file, Message::new(Key::ExifMissingPosition))),
            Some(c) if !geo::in_germany(c) => {
                out.push(about(file, Message::new(Key::OutsideGermanyPhoto)).warning())
            }
            Some(_) => {}
        }
    }
    // "ca. alle zwei Meter" is an orientation value (2.4.2): named only when photos are fewer than half of it.
    if !photos.is_empty() && path >= 8.0 && (photos.len() as f64) * 4.0 < path {
        let message =
            Message::new(Key::FewPhotos).int("photos", photos.len()).with("length", Arg::Metres(path));
        out.push(Finding::new(message).warning());
    }

    for layer in vector {
        vector_data(layer, out);
    }
}

/// The properties of 2.4.1, matched by name without case and punctuation, as the TKU interface does not publish
/// them: label and the words a name may contain.
const PROPERTIES: [(&str, &[&str]); 6] = [
    ("E-Akte", &["eakte"]),
    ("Scan-ID", &["scanid"]),
    ("Ursprung des 3D-Mesh", &["ursprung", "origin"]),
    ("Zeitstempel", &["zeitstempel", "timestamp", "datum", "zeit"]),
    ("Bauverfahren", &["bauverfahren", "verfahren", "method"]),
    ("Gemessene Lagegenauigkeit", &["genauigkeit", "accuracy"]),
];

fn vector_data(layer: &Layer, out: &mut Findings) {
    let normal: Vec<String> = layer
        .fields
        .iter()
        .map(|f| f.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_lowercase())
        .collect();
    let column = |words: &[&str]| normal.iter().position(|n| words.iter().any(|w| n.contains(w)));
    let points = !layer.features.is_empty()
        && layer.features.iter().all(|f| matches!(&f.geometry, Some(Geometry::Points(p)) if p.len() == 1));
    for (label, words) in PROPERTIES {
        // The origin may be the feature's point itself.
        if column(words).is_none() && !(label.starts_with("Ursprung") && points) {
            let mut finding = about(&layer.name, Message::new(Key::FieldMissingVectorData));
            finding.field = Some(label.to_string());
            out.push(finding);
        }
    }
    let accuracy = column(PROPERTIES[5].1);
    for (i, f) in layer.features.iter().enumerate() {
        let position = f.geometry.as_ref().and_then(|g| g.coords().next().copied());
        let at = |message: Message| {
            let mut finding = about(&layer.name, message);
            finding.features = vec![FeatureRef { index: layer.record(i), id: None, position }];
            finding
        };
        let value = f.at(accuracy);
        if let Some(value) = value.as_number().or_else(|| value.as_text().and_then(crate::read::csv::number))
            && value > 0.10
        {
            out.push(at(Message::new(Key::AccuracyTooLow).with("value", Arg::Number(value))));
        }
        if let Some(c) = position
            && !geo::in_germany(c)
        {
            out.push(at(Message::new(Key::OutsideGermanyOrigin)));
        }
    }
}
