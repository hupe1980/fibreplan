//! The files a 3D mesh names: an OBJ's material libraries (`mtllib`), and a material library's textures (`map_Kd`,
//! `bump`, …).

/// The MTL files an OBJ names, by file name; from the first bytes of a mesh, where `mtllib` stands.
pub(crate) fn materials(head: &[u8]) -> Vec<String> {
    names(head, |keyword| keyword == "mtllib", false)
}

/// The textures an MTL names, by file name.
pub(crate) fn textures(mtl: &[u8]) -> Vec<String> {
    names(
        mtl,
        |k| {
            let k = k.to_ascii_lowercase();
            k.starts_with("map_") || matches!(k.as_str(), "bump" | "disp" | "decal" | "refl" | "norm")
        },
        true,
    )
}

/// The names after a keyword. `last`: only the last word (texture statements put options first, `-s 1 1 1 a.png`);
/// otherwise every word (`mtllib a.mtl b.mtl`). Each name loses its folders.
fn names(bytes: &[u8], keyword: impl Fn(&str) -> bool, last: bool) -> Vec<String> {
    let text = String::from_utf8_lossy(bytes);
    let mut out: Vec<String> = Vec::new();
    for line in text.lines() {
        let mut words = line.split_whitespace();
        if !words.next().is_some_and(&keyword) {
            continue;
        }
        let found: Vec<&str> = if last { words.last().into_iter().collect() } else { words.collect() };
        for name in found {
            let file = name.rsplit(['/', '\\']).next().unwrap_or(name).to_string();
            if !out.contains(&file) {
                out.push(file);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn libraries_and_textures() {
        assert_eq!(
            materials(b"# x\nmtllib scan.mtl extra.mtl\nv 0 0 0\nmtllib scan.mtl\n"),
            ["scan.mtl", "extra.mtl"]
        );
        assert_eq!(materials(b"v 0 0 0\n"), Vec::<String>::new());
        let mtl = b"newmtl a\nmap_Kd -s 1 1 1 tex/scan_0.jpg\nbump n.png\nMap_Ks C:\\t\\s.png\nKd 1 1 1\n";
        assert_eq!(textures(mtl), ["scan_0.jpg", "n.png", "s.png"]);
    }
}
