//! Printing texts and asking questions, in the original's style. The
//! texts come translated ([`t!`](crate::t)); the console adds its own
//! prompts' hints and messages.

use crate::format::{color, parse_amount};
use crate::t;
use crate::terminal::{Quit, Term};

const BACKSPACE: u8 = 0x08;
const DELETE: u8 = 0x7f;
const ESCAPE: u8 = 0x1b;

#[derive(Debug)]
pub struct Console<'a, T: Term> {
    term: &'a mut T,
}

impl<'a, T: Term> Console<'a, T> {
    pub fn new(term: &'a mut T) -> Self {
        Console { term }
    }

    /// The terminal itself (to leave raw mode for a while).
    pub fn term(&mut self) -> &mut T {
        self.term
    }

    pub fn write(&mut self, text: &str) {
        self.term.write(text);
    }

    pub fn newline(&mut self) {
        self.term.write("\n");
    }

    /// A text, then a new line.
    pub fn line(&mut self, text: &str) {
        self.term.write(text);
        self.newline();
    }

    pub fn title(&mut self, text: &str) {
        let line = format!("{}{text}{}\n", color::TITLE, color::NORMAL);
        self.term.write(&line);
    }

    fn echo(&mut self, answer: &str) {
        let text = format!("{}{answer}{}\n", color::NAME, color::NORMAL);
        self.term.write(&text);
    }

    /// "<question>?  [Y/n]" answered by one key; Enter takes the default.
    pub fn ask_yes_no(&mut self, question: &str, default_yes: bool) -> Result<bool, Quit> {
        let hint = if default_yes {
            t!("ui-yes-no")
        } else {
            t!("ui-no-yes")
        };
        let text = format!("{question}?  {hint} ");
        self.term.write(&text);
        loop {
            let answer = match self.term.read_key()?.to_ascii_uppercase() {
                b'Y' => true,
                b'N' => false,
                b'\n' => default_yes,
                _ => continue,
            };
            self.echo(&if answer { t!("ui-yes") } else { t!("ui-no") });
            return Ok(answer);
        }
    }

    /// An amount from 0 to `maximum`: Enter = `default`, `>` = the maximum,
    /// K/M suffixes. Asks again until the answer is valid. Enter and `>`
    /// show the amount they stand for, as if typed.
    pub fn ask_amount(&mut self, prompt: &str, default: i64, maximum: i64) -> Result<i64, Quit> {
        loop {
            self.term.write(prompt);
            self.term.write(" ");
            let input = self.read_typed(16)?;
            let amount = parse_amount(&input, default, maximum).filter(|&a| a <= maximum);
            self.end_answer(&input, amount);
            match amount {
                Some(amount) => return Ok(amount),
                None => self.line(&t!("ui-invalid-amount", max = maximum)),
            }
        }
    }

    /// A number from `minimum` to `maximum` (the reset questions); Enter =
    /// `default`.
    pub fn ask_number(
        &mut self,
        prompt: &str,
        minimum: i64,
        maximum: i64,
        default: i64,
    ) -> Result<i64, Quit> {
        loop {
            self.term.write(prompt);
            let range = t!("ui-range", min = minimum, max = maximum, default = default);
            self.term.write(&range);
            self.term.write(" ");
            let input = self.read_typed(12)?;
            let (negative, digits) = match input.trim().strip_prefix('-') {
                Some(rest) => (true, rest),
                None => (false, input.as_str()),
            };
            let value = parse_amount(digits, default, maximum)
                .map(|v| if negative { -v } else { v })
                .filter(|v| (minimum..=maximum).contains(v));
            self.end_answer(&input, value);
            match value {
                Some(value) => return Ok(value),
                None => self.line(&t!("ui-out-of-range", min = minimum, max = maximum)),
            }
        }
    }

    /// One of the keys in `choices` (upper case); Enter or Escape take
    /// `default`.
    pub fn ask_choice(&mut self, prompt: &str, choices: &str, default: u8) -> Result<u8, Quit> {
        self.term.write(prompt);
        self.term.write("  ");
        loop {
            let mut key = self.term.read_key()?.to_ascii_uppercase();
            if key == b'\n' || key == ESCAPE {
                key = default;
            }
            if choices.as_bytes().contains(&key) {
                self.echo(&char::from(key).to_string());
                return Ok(key);
            }
        }
    }

    /// A line of text, at most `max_length` characters.
    pub fn ask_text(&mut self, prompt: &str, max_length: usize) -> Result<String, Quit> {
        self.term.write(prompt);
        self.term.write(" ");
        self.read_line(max_length)
    }

    /// "Press a key" before a screen scrolls away.
    pub fn pause(&mut self) -> Result<(), Quit> {
        self.term.write(&t!("ui-press-key"));
        self.term.read_key()?;
        self.term.write("\r\x1b[K");
        Ok(())
    }

    fn read_line(&mut self, max_length: usize) -> Result<String, Quit> {
        let input = self.read_typed(max_length)?;
        self.end_answer(&input, None);
        Ok(input)
    }

    /// Ends a typed answer's line. A shortcut answer (Enter for the default,
    /// `>` for the maximum) is first replaced on screen by the number it
    /// stands for, the way one-key answers echo their choice.
    fn end_answer(&mut self, input: &str, value: Option<i64>) {
        if let Some(value) = value
            && matches!(input.trim(), "" | ">")
        {
            self.term.write(&"\x08 \x08".repeat(input.len()));
            self.term.write(&value.to_string());
        }
        let text = format!("{}\n", color::NORMAL);
        self.term.write(&text);
    }

    /// The keys of a typed answer, echoed, until Enter (the line is left
    /// open for [`Self::end_answer`]).
    fn read_typed(&mut self, max_length: usize) -> Result<String, Quit> {
        let mut input = String::new();
        self.term.write(color::NAME);
        loop {
            match self.term.read_key()? {
                b'\n' => break,
                BACKSPACE | DELETE => {
                    if input.pop().is_some() {
                        self.term.write("\x08 \x08");
                    }
                }
                key if (0x20..0x7f).contains(&key) && input.len() < max_length => {
                    input.push(char::from(key));
                    self.term.write(&char::from(key).to_string());
                }
                _ => {}
            }
        }
        Ok(input)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terminal::ScriptedTerm;

    fn run<R>(keys: &str, f: impl FnOnce(&mut Console<ScriptedTerm>) -> R) -> (R, String) {
        let mut term = ScriptedTerm::new(keys);
        let result = f(&mut Console::new(&mut term));
        (result, term.plain_output())
    }

    #[test]
    fn yes_no_takes_the_default_on_enter() {
        let (answer, out) = run("x\n", |c| c.ask_yes_no("Continue", true));
        assert_eq!(answer, Ok(true));
        assert_eq!(out, "Continue?  [Y/n] Yes\n");
        let (answer, out) = run("n", |c| c.ask_yes_no("Continue", false));
        assert_eq!(answer, Ok(false));
        assert_eq!(out, "Continue?  [y/N] No\n");
    }

    #[test]
    fn amounts_are_asked_again_until_valid() {
        let (amount, out) = run("500\n2k\x7f5\n", |c| c.ask_amount("How many?", 0, 100));
        assert_eq!(amount, Ok(25));
        assert!(out.contains("Please enter an amount from 0 to 100"));
        let (amount, _) = run(">\n", |c| c.ask_amount("How many?", 0, 100));
        assert_eq!(amount, Ok(100));
        let (_, out) = run("x\n\n", |c| c.ask_amount("How many?", 0, 25_000));
        assert!(out.contains("from 0 to 25,000 "));
    }

    #[test]
    fn shortcut_amounts_show_their_number() {
        let (amount, out) = run("\n", |c| c.ask_amount("How much will you give?", 15, 53));
        assert_eq!(amount, Ok(15));
        assert_eq!(out, "How much will you give? 15\n");
        let (amount, out) = run(">\n", |c| c.ask_amount("How many?", 0, 100));
        assert_eq!(amount, Ok(100));
        assert_eq!(out, "How many? >\x08 \x08100\n");
        let (_, out) = run("12\n", |c| c.ask_amount("How many?", 0, 100));
        assert_eq!(out, "How many? 12\n");
        let (_, out) = run("x\n\n", |c| c.ask_amount("How many?", 7, 100));
        assert!(out.starts_with("How many? x\n"));
        assert!(out.ends_with("How many? 7\n"));
    }

    #[test]
    fn numbers_stay_in_their_range() {
        let (value, out) = run("-3\n40\n\n", |c| c.ask_number("Turns", -2, 30, 20));
        assert_eq!(value, Ok(20));
        assert!(out.contains("Turns  [-2 to 30, Enter=20]"));
        assert_eq!(
            out.matches("Please enter a number from -2 to 30.").count(),
            2
        );
        let (value, _) = run("-2\n", |c| c.ask_number("Turns", -2, 30, 20));
        assert_eq!(value, Ok(-2));
    }

    #[test]
    fn choices_accept_listed_keys_only() {
        let (key, out) = run("zb", |c| c.ask_choice("Choice", "ABC", b'C'));
        assert_eq!(key, Ok(b'B'));
        assert!(out.ends_with("B\n"));
        let (key, _) = run("\x1b", |c| c.ask_choice("Choice", "ABC", b'C'));
        assert_eq!(key, Ok(b'C'));
    }

    #[test]
    fn text_is_capped_and_ctrl_c_quits() {
        let (text, _) = run("Gregorious the Great\n", |c| c.ask_text("Name", 10));
        assert_eq!(text, Ok("Gregorious".to_string()));
        let (text, _) = run("abc\x03", |c| c.ask_text("Name", 10));
        assert_eq!(text, Err(Quit));
        let (paused, out) = run("", |c| c.pause());
        assert_eq!(paused, Err(Quit));
        assert_eq!(out, "[Press a key]");
    }
}
