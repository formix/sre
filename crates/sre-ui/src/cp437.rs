//! DOS code page 437, the encoding of the original's `.ANS`, `.MSG` and
//! `.TXT` screens.

/// Unicode code points of the CP437 bytes 0x80..0xFF.
const UPPER_HALF: [char; 128] = [
    'Ç', 'ü', 'é', 'â', 'ä', 'à', 'å', 'ç', 'ê', 'ë', 'è', 'ï', 'î', 'ì', 'Ä', 'Å', //
    'É', 'æ', 'Æ', 'ô', 'ö', 'ò', 'û', 'ù', 'ÿ', 'Ö', 'Ü', '¢', '£', '¥', '₧', 'ƒ', //
    'á', 'í', 'ó', 'ú', 'ñ', 'Ñ', 'ª', 'º', '¿', '⌐', '¬', '½', '¼', '¡', '«', '»', //
    '░', '▒', '▓', '│', '┤', '╡', '╢', '╖', '╕', '╣', '║', '╗', '╝', '╜', '╛', '┐', //
    '└', '┴', '┬', '├', '─', '┼', '╞', '╟', '╚', '╔', '╩', '╦', '╠', '═', '╬', '╧', //
    '╨', '╤', '╥', '╙', '╘', '╒', '╓', '╫', '╪', '┘', '┌', '█', '▄', '▌', '▐', '▀', //
    'α', 'ß', 'Γ', 'π', 'Σ', 'σ', 'µ', 'τ', 'Φ', 'Θ', 'Ω', 'δ', '∞', 'φ', 'ε', '∩', //
    '≡', '±', '≥', '≤', '⌠', '⌡', '÷', '≈', '°', '∙', '·', '√', 'ⁿ', '²', '■', '\u{a0}',
];

/// DOS end-of-file mark; a SAUCE record may follow it.
const END_OF_FILE: u8 = 0x1A;

/// Converts CP437 text to UTF-8. Bytes below 0x80 are kept, so ANSI escape
/// sequences and line ends pass through unchanged.
pub fn to_utf8(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|&b| {
            if b < 0x80 {
                char::from(b)
            } else {
                UPPER_HALF[usize::from(b - 0x80)]
            }
        })
        .collect()
}

/// A screen file ready to print: CP437 converted, cut at the DOS
/// end-of-file mark.
pub fn screen(bytes: &[u8]) -> String {
    let end = bytes
        .iter()
        .position(|&b| b == END_OF_FILE)
        .unwrap_or(bytes.len());
    to_utf8(&bytes[..end])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_box_drawing_and_keeps_escapes() {
        assert_eq!(to_utf8(b"\x1b[1;44m\xdc\xdb\xdf\r\n"), "\x1b[1;44m▄█▀\r\n");
        assert_eq!(
            to_utf8(&[0x80, 0xc9, 0xcd, 0xbb, 0xe1, 0xff]),
            "Ç╔═╗ß\u{a0}"
        );
    }

    #[test]
    fn a_screen_stops_at_the_end_of_file_mark() {
        assert_eq!(screen(b"Hi\x1aSAUCE00"), "Hi");
        assert_eq!(screen(b"no mark"), "no mark");
    }

    #[test]
    fn the_original_screens_convert() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../re/unpacked/SCREENS/TIMEUP.ANS"
        );
        let text = screen(&std::fs::read(path).unwrap());
        assert!(text.contains("You have run ou"));
        assert!(text.contains('▄'));
    }
}
