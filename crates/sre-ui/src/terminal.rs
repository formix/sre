//! The terminal (`docs/DESIGN.md`, "Terminal UI"): raw single-key input and
//! direct ANSI output. It works on a pipe too (scripted runs, tests).

use std::io::{self, Read, Write};
use std::os::fd::AsFd;
use std::time::{Duration, Instant};

use rustix::termios::{self, InputModes, LocalModes, OptionalActions, SpecialCodeIndex, Termios};

/// The player pressed Ctrl+C, or the input ended. The program unwinds to
/// `main`, which restores the terminal and releases the galaxy; the game
/// was saved after the last completed step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quit;

impl std::fmt::Display for Quit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("quit requested")
    }
}

impl std::error::Error for Quit {}

/// What the console needs from a terminal; tests use a scripted one.
pub trait Term {
    fn write(&mut self, text: &str);
    /// The next key; Enter is `\n`.
    fn read_key(&mut self) -> Result<u8, Quit>;
    /// Leaves raw mode for a while (e.g. while waiting for the galaxy lock,
    /// so that Ctrl+C interrupts as usual).
    fn suspend_raw_mode(&mut self) {}
    fn resume_raw_mode(&mut self) {}
}

const CTRL_C: u8 = 0x03;
const CTRL_D: u8 = 0x04;

/// The environment variable that sets the simulated modem speed, in bits
/// per second; unset or `0` prints at full speed.
pub const MODEM_SPEED_ENV: &str = "SRE_MODEM_SPEED";

/// Bits a modem sends per character: a start bit, 8 data bits and a stop
/// bit (8N1).
const BITS_PER_CHAR: u64 = 10;

/// Paces the output like a serial line of the given speed.
#[derive(Debug)]
struct Modem {
    /// The time one character takes on the line.
    char_time: Duration,
    /// When the line is free again.
    free_at: Instant,
}

impl Modem {
    /// The modem for a speed in bits per second, `None` at full speed (0).
    fn new(bits_per_second: u64) -> Option<Modem> {
        if bits_per_second == 0 {
            return None;
        }
        Some(Modem {
            char_time: Duration::from_nanos(BITS_PER_CHAR * 1_000_000_000 / bits_per_second),
            free_at: Instant::now(),
        })
    }

    /// The modem `SRE_MODEM_SPEED` asks for; a value that is not a number
    /// is reported once and ignored.
    fn from_env() -> Option<Modem> {
        let value = std::env::var(MODEM_SPEED_ENV).ok()?;
        match value.trim().parse::<u64>() {
            Ok(speed) => Modem::new(speed),
            Err(_) => {
                eprintln!(
                    "sre: ignoring {MODEM_SPEED_ENV}={value:?} (not a number of bits per second)"
                );
                None
            }
        }
    }

    /// Sends the bytes one at a time, each when the line is free. The
    /// schedule is kept against the clock, so that sleeping late does not
    /// slow the line down; an idle line starts again right away.
    fn send(&mut self, out: &mut impl Write, bytes: &[u8]) {
        self.free_at = self.free_at.max(Instant::now());
        for byte in bytes {
            // Nowhere left to report a failed write.
            let _ = out.write_all(std::slice::from_ref(byte));
            let _ = out.flush();
            self.free_at += self.char_time;
            let now = Instant::now();
            if self.free_at > now {
                std::thread::sleep(self.free_at - now);
            }
        }
    }
}

#[derive(Debug)]
pub struct Terminal {
    /// The settings to restore, when stdin is a terminal.
    saved: Option<Termios>,
    raw: bool,
    /// The simulated modem, if `SRE_MODEM_SPEED` asks for one.
    modem: Option<Modem>,
}

impl Terminal {
    /// Puts the terminal in raw mode (no echo, no line buffering, Ctrl+C
    /// read as a key); restored when dropped.
    pub fn new() -> Terminal {
        let stdin = io::stdin();
        let saved = if termios::isatty(stdin.as_fd()) {
            termios::tcgetattr(stdin.as_fd()).ok()
        } else {
            None
        };
        let mut terminal = Terminal {
            saved,
            raw: false,
            modem: Modem::from_env(),
        };
        terminal.enter_raw_mode();
        terminal
    }

    fn leave_raw_mode(&mut self) {
        if let (true, Some(saved)) = (self.raw, &self.saved) {
            let _ = termios::tcsetattr(io::stdin().as_fd(), OptionalActions::Flush, saved);
            self.raw = false;
        }
    }

    fn enter_raw_mode(&mut self) {
        let Some(saved) = &self.saved else {
            return;
        };
        let mut mode = saved.clone();
        mode.local_modes &= !(LocalModes::ICANON | LocalModes::ECHO | LocalModes::ISIG);
        mode.input_modes &= !(InputModes::IXON | InputModes::ICRNL);
        mode.special_codes[SpecialCodeIndex::VMIN] = 1;
        mode.special_codes[SpecialCodeIndex::VTIME] = 0;
        self.raw = termios::tcsetattr(io::stdin().as_fd(), OptionalActions::Flush, &mode).is_ok();
    }
}

impl Default for Terminal {
    fn default() -> Self {
        Terminal::new()
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        self.leave_raw_mode();
    }
}

impl Term for Terminal {
    fn suspend_raw_mode(&mut self) {
        self.leave_raw_mode();
    }

    fn resume_raw_mode(&mut self) {
        self.enter_raw_mode();
    }

    fn write(&mut self, text: &str) {
        let mut out = io::stdout().lock();
        if let Some(modem) = &mut self.modem {
            modem.send(&mut out, text.as_bytes());
            return;
        }
        // Nowhere left to report a failed write.
        let _ = out.write_all(text.as_bytes());
        let _ = out.flush();
    }

    fn read_key(&mut self) -> Result<u8, Quit> {
        let mut key = [0u8; 1];
        loop {
            match io::stdin().lock().read(&mut key) {
                Ok(0) => return Err(Quit),
                Ok(_) => break,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(_) => return Err(Quit),
            }
        }
        match key[0] {
            CTRL_C => Err(Quit),
            CTRL_D if self.raw => Err(Quit),
            b'\r' => Ok(b'\n'),
            k => Ok(k),
        }
    }
}

/// A terminal fed from a script, for tests: the keys to press, and
/// everything written.
#[derive(Debug, Default)]
pub struct ScriptedTerm {
    keys: std::collections::VecDeque<u8>,
    pub output: String,
}

impl ScriptedTerm {
    pub fn new(keys: &str) -> ScriptedTerm {
        ScriptedTerm {
            keys: keys.bytes().collect(),
            output: String::new(),
        }
    }

    /// The output without ANSI color sequences.
    pub fn plain_output(&self) -> String {
        ScriptedTerm::strip_colors(&self.output)
    }

    /// A text without its ANSI escape sequences.
    pub fn strip_colors(text: &str) -> String {
        let mut out = String::new();
        let mut chars = text.chars();
        while let Some(c) = chars.next() {
            if c == '\x1b' {
                for c in chars.by_ref() {
                    if c.is_ascii_alphabetic() {
                        break;
                    }
                }
            } else {
                out.push(c);
            }
        }
        out
    }
}

impl Term for ScriptedTerm {
    fn write(&mut self, text: &str) {
        self.output.push_str(text);
    }

    fn read_key(&mut self) -> Result<u8, Quit> {
        match self.keys.pop_front() {
            None | Some(CTRL_C) => Err(Quit),
            Some(b'\r') => Ok(b'\n'),
            Some(k) => Ok(k),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_speed_has_no_modem() {
        assert!(Modem::new(0).is_none());
    }

    #[test]
    fn a_character_takes_ten_bits() {
        let modem = Modem::new(9600).unwrap();
        assert_eq!(modem.char_time, Duration::from_nanos(1_041_666));
    }

    #[test]
    fn the_modem_paces_the_bytes() {
        // 96 characters at 9600 bit/s take 0.1 s.
        let mut modem = Modem::new(9600).unwrap();
        let mut out = Vec::new();
        let start = Instant::now();
        modem.send(&mut out, &[b'x'; 96]);
        assert_eq!(out, [b'x'; 96]);
        assert!(start.elapsed() >= Duration::from_millis(99));
    }
}
