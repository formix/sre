//! The original's colors and number style, and reading the amounts
//! players type.

/// ANSI colors (`docs/DESIGN.md`, "Terminal UI").
pub mod color {
    pub const RESET: &str = "\x1b[0m";
    pub const NORMAL: &str = "\x1b[0;37m";
    pub const NUMBER: &str = "\x1b[1;36m";
    pub const NAME: &str = "\x1b[1;37m";
    pub const TITLE: &str = "\x1b[1;33m";
    pub const MENU_KEY: &str = "\x1b[1;31m";
    pub const MENU_ITEM: &str = "\x1b[0;32m";
    pub const WARNING: &str = "\x1b[1;31m";

    /// A DOS text color 0..15 (the pirates' colors): 0..7 normal, 8..15
    /// bright, in the PC palette's order.
    pub fn dos(color: u8) -> String {
        // PC: black, blue, green, cyan, red, magenta, brown, light gray.
        const ANSI: [u8; 8] = [0, 4, 2, 6, 1, 5, 3, 7];
        let bright = u8::from(color & 8 != 0);
        format!("\x1b[{bright};3{}m", ANSI[usize::from(color & 7)])
    }
}

/// A number highlighted as in texts, for lines built outside a message.
pub fn number(amount: i64) -> String {
    format!(
        "{}{}{}",
        color::NUMBER,
        group_thousands(amount),
        color::NORMAL
    )
}

/// "96404" → "96,404"; numbers below 10,000 stay plain ("2760"), as the
/// original prints them (verified on all screenshots, `verification.md`).
pub fn group_thousands(amount: i64) -> String {
    let digits = amount.unsigned_abs().to_string();
    if digits.len() < 5 {
        return amount.to_string();
    }
    let mut out = String::with_capacity(digits.len() + digits.len() / 3 + 1);
    if amount < 0 {
        out.push('-');
    }
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// Reads an amount typed by the player, with the original's shortcuts
/// (`SCREENS/NEWPLAYE.MSG`): Enter = the default, `>` = the maximum, a `K`
/// or `M` suffix multiplies by 1,000 or 1,000,000. `None` when invalid.
pub fn parse_amount(input: &str, default: i64, maximum: i64) -> Option<i64> {
    let input = input.trim();
    if input.is_empty() {
        return Some(default);
    }
    if input == ">" {
        return Some(maximum);
    }
    let (digits, multiplier) = match input.chars().last()?.to_ascii_uppercase() {
        'K' => (&input[..input.len() - 1], 1_000),
        'M' => (&input[..input.len() - 1], 1_000_000),
        _ => (input, 1),
    };
    if digits.is_empty() || digits.len() > 12 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse::<i64>().ok()?.checked_mul(multiplier)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dos_colors_map_to_ansi() {
        assert_eq!(color::dos(10), "\x1b[1;32m");
        assert_eq!(color::dos(6), "\x1b[0;33m");
        assert_eq!(color::dos(9), "\x1b[1;34m");
    }

    #[test]
    fn thousands_only_from_10000() {
        assert_eq!(group_thousands(2760), "2760");
        assert_eq!(group_thousands(9999), "9999");
        assert_eq!(group_thousands(10_488), "10,488");
        assert_eq!(group_thousands(124_763), "124,763");
        assert_eq!(group_thousands(2_000_000_000), "2,000,000,000");
        assert_eq!(group_thousands(-96_404), "-96,404");
        assert_eq!(group_thousands(-50), "-50");
    }

    #[test]
    fn amounts_with_shortcuts() {
        assert_eq!(parse_amount("", 7, 100), Some(7));
        assert_eq!(parse_amount(" > ", 7, 100), Some(100));
        assert_eq!(parse_amount("25", 7, 100), Some(25));
        assert_eq!(parse_amount("3k", 7, 100), Some(3000));
        assert_eq!(parse_amount("2M", 7, 100), Some(2_000_000));
        assert_eq!(parse_amount("K", 7, 100), None);
        assert_eq!(parse_amount("-5", 7, 100), None);
        assert_eq!(parse_amount("1.5k", 7, 100), None);
        assert_eq!(
            parse_amount("999999999999M", 7, 100),
            Some(999_999_999_999_000_000)
        );
        assert_eq!(parse_amount("9999999999999", 7, 100), None);
    }
}
