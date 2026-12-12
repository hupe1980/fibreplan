//! Code page 437, the code page of old ZIP archivers for file names without the UTF-8 flag.

/// The characters of 0x80–0xFF; the rest is ASCII.
const HIGH: &str = "ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜ¢£¥₧ƒáíóúñÑªº¿⌐¬½¼¡«»░▒▓│┤╡╢╖╕╣║╗╝╜╛┐└┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀αßΓπΣσµτΦΘΩδ∞φε∩≡±≥≤⌠⌡÷≈°∙·√ⁿ²■\u{a0}";

pub(crate) fn decode(raw: &[u8]) -> String {
    raw.iter()
        .map(
            |&b| {
                if b < 0x80 { char::from(b) } else { HIGH.chars().nth(usize::from(b - 0x80)).unwrap_or('?') }
            },
        )
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn umlauts() {
        assert_eq!(super::HIGH.chars().count(), 128);
        assert_eq!(super::decode(b"Stra\xe1e \x84\x94\x81 \x8e\x99\x9a"), "Straße äöü ÄÖÜ");
    }
}
