//! Windows-1252, the code page GIS programs write DBF tables in by default.

/// The characters of 0x80–0x9F; the rest of the code page is Latin-1. The five holes are the C1 controls, as in the
/// WHATWG encoding standard.
const HIGH: [char; 32] = [
    '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', 'Ž', '\u{8f}', //
    '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9d}', 'ž', 'Ÿ',
];

pub(crate) fn decode(raw: &[u8]) -> String {
    raw.iter()
        .map(|&b| if (0x80..0xa0).contains(&b) { HIGH[usize::from(b - 0x80)] } else { char::from(b) })
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn german_text() {
        assert_eq!(super::decode(b"\x84Stra\xdfe\x93 \x96 12 \x80"), "„Straße“ – 12 €");
    }
}
