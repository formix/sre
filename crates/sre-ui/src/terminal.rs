//! The terminal (`docs/DESIGN.md`, "Terminal UI"): raw single-key input and
//! direct ANSI output. It works on a pipe too (scripted runs, tests).

use std::io::{self, Read, Write};
use std::os::fd::AsFd;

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

#[derive(Debug)]
pub struct Terminal {
    /// The settings to restore, when stdin is a terminal.
    saved: Option<Termios>,
    raw: bool,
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
        let mut terminal = Terminal { saved, raw: false };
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
