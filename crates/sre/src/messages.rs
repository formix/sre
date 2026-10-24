//! Messages on screen (`docs/game/messages.md`, segment `58b5`): reading
//! with reply, quoted reply, delete or keep; choosing the empires; the
//! line editor.

use sre_core::message::{self, LINE_WIDTH, MAX_LINES, MAX_PUBLIC_DAYS, Message};
use sre_ui::i18n::name;
use sre_ui::{Term, t};

use crate::error::Result;
use crate::session::Session;

const ESCAPE: u8 = 0x1b;

/// The editor's ruler (`58b5:0b73`), over the text after "NN: ".
const RULER: &str = "   [---+----|----+----|----+----|----+----|----+----|----+----|----+----]";

/// What a reply carries over from the message read.
struct Reply {
    to: Vec<usize>,
    public: bool,
    lines: Vec<String>,
}

impl<T: Term> Session<'_, T> {
    /// "Read Messages" (`58b5:1eb3`): the player's mail and the public posts,
    /// oldest first. `quiet` says nothing when there is none (the reading at
    /// the start of a session).
    pub(crate) fn read_messages(&mut self, quiet: bool) -> Result<()> {
        let me = self.empire().number;
        message::expire(&mut self.messages, self.now);
        let mut order = message::inbox(&self.messages, me);
        if order.is_empty() {
            if !quiet {
                self.console.line(&t!("msg-none"));
            }
            return Ok(());
        }
        let mut k = 0;
        while k < order.len() {
            let index = order[k];
            k += 1;
            let shown = self.messages[index].clone();
            self.show_message(&shown, me);
            let (keys, prompt) = if shown.public {
                ("KDQ", t!("msg-public-ask"))
            } else {
                ("KRDQ", t!("msg-ask"))
            };
            let key = self.console.ask_choice(&prompt, keys, b'K')?;
            let mut reply = None;
            if key == b'R' || key == b'Q' {
                reply = self.prepare_reply(&shown, me, key == b'Q')?;
            }
            if key != b'K' {
                let before = self.messages.len();
                message::delete_for(&mut self.messages, index, me);
                if self.messages.len() < before {
                    for later in &mut order[k..] {
                        if *later > index {
                            *later -= 1;
                        }
                    }
                }
            }
            self.save_all()?;
            if let Some(reply) = reply {
                self.write_message(&reply.to, reply.public, reply.lines)?;
            }
        }
        Ok(())
    }

    fn show_message(&mut self, m: &Message, me: usize) {
        let line = "─".repeat(60);
        self.console.newline();
        self.console.line(&line);
        let from = if m.anonymous {
            t!("msg-anonymous-name")
        } else {
            name(&m.from)
        };
        self.console.line(&t!("msg-from", empire = from));
        let to = if m.public {
            t!("msg-public-to")
        } else {
            let names: Vec<String> = m
                .addressees()
                .into_iter()
                .map(|slot| self.empire_name(slot))
                .collect();
            if !names.is_empty() && names.len() == self.empires.len() {
                t!("msg-all")
            } else {
                crate::screens::join(&names)
            }
        };
        self.console.line(&t!("msg-to", empires = to));
        let mut flags = Vec::new();
        if m.anonymous {
            flags.push(t!("msg-flag-anonymous"));
        }
        if m.public {
            flags.push(t!("msg-flag-public"));
        }
        if !flags.is_empty() {
            self.console.line(&t!("msg-flags", flags = flags.join(" ")));
        }
        if m.intercepted_by(me) {
            self.console.line(&t!("msg-spy"));
        }
        self.console.line(&line);
        for text in &m.lines {
            self.console.line(text);
        }
        self.console.line(&line);
    }

    /// The reply's options (`58b5:15db`).
    fn prepare_reply(
        &mut self,
        original: &Message,
        me: usize,
        quoted: bool,
    ) -> Result<Option<Reply>> {
        let lines = if quoted {
            message::quote(original)
        } else {
            Vec::new()
        };
        if self.console.ask_yes_no(&t!("msg-reply-public"), false)? {
            return Ok(Some(Reply {
                to: Vec::new(),
                public: true,
                lines,
            }));
        }
        let others = original
            .addressees()
            .into_iter()
            .filter(|&s| s != me && s != original.sender)
            .count();
        let copy_all = others > 0 && self.console.ask_yes_no(&t!("msg-reply-copy"), false)?;
        let include_author =
            original.anonymous && self.console.ask_yes_no(&t!("msg-reply-author"), false)?;
        let to = message::reply_recipients(original, me, copy_all, include_author);
        // An erased empire cannot be written to.
        let to: Vec<usize> = to
            .into_iter()
            .filter(|s| self.empires.iter().any(|e| e.number == *s))
            .collect();
        if to.is_empty() {
            self.console.line(&t!("msg-no-one"));
            return Ok(None);
        }
        // The anonymous author stays unnamed.
        let names: Vec<String> = to
            .iter()
            .map(|&slot| {
                if slot == original.sender && original.anonymous {
                    t!("msg-anonymous-name")
                } else {
                    self.empire_name(slot)
                }
            })
            .collect();
        self.console.line(&t!(
            "msg-destinations",
            empires = crate::screens::join(&names)
        ));
        Ok(Some(Reply {
            to,
            public: false,
            lines,
        }))
    }

    /// "Send Messages" (`58b5:1ce9`): the empires, then the message.
    /// Returns whether one was sent.
    pub(crate) fn send_message(&mut self) -> Result<bool> {
        self.console.newline();
        let Some((to, public)) = self.choose_destinations()? else {
            return Ok(false);
        };
        self.write_message(&to, public, Vec::new())
    }

    /// "Choose Empires [* for a public message]" (`58b5:181e`): letters
    /// toggle empires, Z all of them, ? lists them, * makes a public post,
    /// Enter ends.
    fn choose_destinations(&mut self) -> Result<Option<(Vec<usize>, bool)>> {
        let letter = |slot: usize| char::from(b'A' + slot as u8);
        let mut chosen: Vec<usize> = Vec::new();
        self.console.write(&t!("msg-choose"));
        self.console.write(" ");
        loop {
            let key = self.console.term().read_key()?.to_ascii_uppercase();
            match key {
                b'\n' => break,
                ESCAPE => {
                    self.console.newline();
                    return Ok(None);
                }
                b'*' => {
                    self.console.line(&format!("* {}", t!("msg-public-to")));
                    return Ok(Some((Vec::new(), true)));
                }
                b'?' => {
                    self.console.newline();
                    let list: Vec<String> = self
                        .empires
                        .iter()
                        .map(|e| format!("({}) {}", letter(e.number), e.name))
                        .collect();
                    for entry in list {
                        self.console.line(&entry);
                    }
                    self.console.write(&t!("msg-choose"));
                    self.console.write(" ");
                }
                b'Z' => {
                    let all: Vec<usize> = self.empires.iter().map(|e| e.number).collect();
                    if chosen.len() == all.len() {
                        chosen.clear();
                    } else {
                        chosen = all;
                    }
                    self.console.write("Z");
                }
                b'A'..=b'Y' => {
                    let slot = usize::from(key - b'A');
                    if !self.empires.iter().any(|e| e.number == slot) {
                        continue;
                    }
                    if let Some(i) = chosen.iter().position(|&s| s == slot) {
                        chosen.remove(i);
                        self.console.write(&format!("-{}", letter(slot)));
                    } else {
                        chosen.push(slot);
                        self.console.write(&letter(slot).to_string());
                    }
                }
                _ => {}
            }
        }
        self.console.newline();
        if chosen.is_empty() {
            return Ok(None);
        }
        chosen.sort_unstable();
        let names: Vec<String> = chosen.iter().map(|&s| self.empire_name(s)).collect();
        self.console.line(&t!(
            "msg-destinations",
            empires = crate::screens::join(&names)
        ));
        Ok(Some((chosen, false)))
    }

    /// The editor, the anonymity and the days of a public post, then the
    /// message goes (`58b5:195c`).
    fn write_message(&mut self, to: &[usize], public: bool, start: Vec<String>) -> Result<bool> {
        let Some(lines) = self.edit_lines(start)? else {
            return Ok(false);
        };
        // Resource Messages.Anonymous: yes.
        let anonymous = self.console.ask_yes_no(&t!("msg-ask-anonymous"), false)?;
        let days = if public {
            Some(
                self.console
                    .ask_number(&t!("msg-ask-days"), 1, MAX_PUBLIC_DAYS, 7)?,
            )
        } else {
            None
        };
        let me = self.index();
        let m = Message::new(&self.empires[me], to, days, anonymous, lines, self.now);
        message::send(&mut self.messages, &mut self.empires[me], m);
        self.console.line(&t!("msg-sent"));
        self.save_all()?;
        Ok(true)
    }

    /// The line editor (`58b5:0b54`): numbered lines up to 99; a line
    /// starting with / is a command: /S saves, /A aborts, /L lists, /C
    /// clears. `None` when aborted or empty.
    fn edit_lines(&mut self, start: Vec<String>) -> Result<Option<Vec<String>>> {
        let mut lines = start;
        self.console.line(&t!("msg-lines", lines = MAX_LINES));
        self.console.line(RULER);
        for (i, text) in lines.iter().enumerate() {
            self.console.line(&format!("{:2}: {text}", i + 1));
        }
        loop {
            if lines.len() >= MAX_LINES {
                break;
            }
            let prompt = format!("{:2}:", lines.len() + 1);
            let text = self.console.ask_text(&prompt, LINE_WIDTH)?;
            let command = text
                .strip_prefix('/')
                .map(|c| c.trim().to_ascii_uppercase());
            match command.as_deref() {
                None => lines.push(text),
                Some("S") => break,
                Some("A") => {
                    if self.console.ask_yes_no(&t!("msg-sure"), false)? {
                        self.console.line(&t!("msg-aborting"));
                        return Ok(None);
                    }
                }
                Some("L") => {
                    self.console.line(&t!("msg-list"));
                    for (i, text) in lines.iter().enumerate() {
                        self.console.line(&format!("{:2}: {text}", i + 1));
                    }
                }
                Some("C") => {
                    if self.console.ask_yes_no(&t!("msg-sure"), false)? {
                        lines.clear();
                        self.console.line(&t!("msg-cleared"));
                    }
                }
                Some(_) => self.console.line(&t!("msg-commands")),
            }
        }
        if lines.iter().all(|l| l.trim().is_empty()) {
            self.console.line(&t!("msg-aborting"));
            return Ok(None);
        }
        Ok(Some(lines))
    }
}
