//! Messages between empires (`docs/game/messages.md`, segment `58b5`):
//! private mail to chosen empires or public posts, read at the start of a
//! session or from the Galaxy Menu, and intercepted by planted spies.

use crate::MAX_EMPIRES;
use crate::empire::Empire;

/// "You have 99 lines for the message."
pub const MAX_LINES: usize = 99;
/// The editor's ruler is 70 columns wide.
pub const LINE_WIDTH: usize = 70;
/// A public message stays up 1..30 days.
pub const MAX_PUBLIC_DAYS: i64 = 30;

const SECONDS_PER_DAY: i64 = 86_400;

/// One reader of a private message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Recipient {
    pub slot: usize,
    /// "(reported by a spy)": a copy intercepted by this reader's spy.
    pub intercepted: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    /// The sender's slot.
    pub sender: usize,
    /// The sender's empire name when written ("<Anonymous>" is shown
    /// instead when `anonymous`).
    pub from: String,
    pub anonymous: bool,
    /// A public post: every empire reads it until it expires.
    pub public: bool,
    /// Seconds since the epoch.
    pub written: i64,
    /// Public posts only.
    pub expires: Option<i64>,
    pub lines: Vec<String>,
    /// Private messages: who still has it.
    pub recipients: Vec<Recipient>,
    /// Public posts: the empires that deleted it from their reading.
    pub dismissed: Vec<usize>,
}

impl Message {
    /// A private message to `to`, or a public post when `public_days` is
    /// given.
    pub fn new(
        sender: &Empire,
        to: &[usize],
        public_days: Option<i64>,
        anonymous: bool,
        lines: Vec<String>,
        now: i64,
    ) -> Message {
        Message {
            sender: sender.number,
            from: sender.name.clone(),
            anonymous,
            public: public_days.is_some(),
            written: now,
            expires: public_days.map(|days| now + days.clamp(1, MAX_PUBLIC_DAYS) * SECONDS_PER_DAY),
            lines,
            recipients: if public_days.is_some() {
                Vec::new()
            } else {
                to.iter()
                    .map(|&slot| Recipient {
                        slot,
                        intercepted: false,
                    })
                    .collect()
            },
            dismissed: Vec::new(),
        }
    }

    pub fn is_for(&self, slot: usize) -> bool {
        self.recipients.iter().any(|r| r.slot == slot)
    }

    fn recipient(&self, slot: usize) -> Option<&Recipient> {
        self.recipients.iter().find(|r| r.slot == slot)
    }

    /// Read by `slot` through a planted spy.
    pub fn intercepted_by(&self, slot: usize) -> bool {
        self.recipient(slot).is_some_and(|r| r.intercepted)
    }

    /// The addressees, as written (without the spies).
    pub fn addressees(&self) -> Vec<usize> {
        self.recipients
            .iter()
            .filter(|r| !r.intercepted)
            .map(|r| r.slot)
            .collect()
    }
}

/// Sends a message (`58b5:1ce9`): every empire that planted a spy on the
/// sender, and is not already a reader, gets a copy and uses up one of its
/// interceptions.
pub fn send(messages: &mut Vec<Message>, sender: &mut Empire, mut message: Message) {
    if !message.public {
        for slot in 0..MAX_EMPIRES {
            if sender.intercepts[slot] > 0 && slot != sender.number && !message.is_for(slot) {
                message.recipients.push(Recipient {
                    slot,
                    intercepted: true,
                });
                sender.intercepts[slot] -= 1;
            }
        }
    }
    messages.push(message);
}

/// The messages `slot` reads, oldest first: its private mail, and the
/// public posts it has not deleted.
pub fn inbox(messages: &[Message], slot: usize) -> Vec<usize> {
    let mut found: Vec<usize> = (0..messages.len())
        .filter(|&i| {
            let m = &messages[i];
            if m.public {
                !m.dismissed.contains(&slot)
            } else {
                m.is_for(slot)
            }
        })
        .collect();
    found.sort_by_key(|&i| messages[i].written);
    found
}

/// `slot` deletes message `index`: it leaves that empire's mail, and goes
/// once no one has it.
pub fn delete_for(messages: &mut Vec<Message>, index: usize, slot: usize) {
    let m = &mut messages[index];
    if m.public {
        if !m.dismissed.contains(&slot) {
            m.dismissed.push(slot);
        }
    } else {
        m.recipients.retain(|r| r.slot != slot);
        if m.recipients.is_empty() {
            messages.remove(index);
        }
    }
}

/// Public posts come down when they expire.
// RE-CHECK(logic): private messages are kept until deleted; the original's
// packing of old messages (SRE MSGPACK) is not traced [orig 58b5:1eb3]
pub fn expire(messages: &mut Vec<Message>, now: i64) {
    messages.retain(|m| m.expires.is_none_or(|t| t > now));
}

/// An empire left the galaxy: its mail and its spies go.
pub fn forget_empire(messages: &mut Vec<Message>, empires: &mut [Empire], slot: usize) {
    for m in messages.iter_mut() {
        m.recipients.retain(|r| r.slot != slot);
        m.dismissed.retain(|&s| s != slot);
    }
    messages.retain(|m| m.public || !m.recipients.is_empty());
    for e in empires {
        e.intercepts[slot] = 0;
    }
}

/// Who a reply goes to (`58b5:15db`): the author, unless it wrote
/// anonymously and is not asked for ("Include the original (anonymous)
/// author"); with "Send a copy to all original recipients", the others it
/// was addressed to. Never the replier itself.
pub fn reply_recipients(
    original: &Message,
    replier: usize,
    copy_all: bool,
    include_anonymous_author: bool,
) -> Vec<usize> {
    let mut to = Vec::new();
    if !original.anonymous || include_anonymous_author {
        to.push(original.sender);
    }
    if copy_all {
        to.extend(original.addressees());
    }
    let mut unique = Vec::new();
    for slot in to {
        if slot != replier && !unique.contains(&slot) {
            unique.push(slot);
        }
    }
    unique
}

/// A quoted reply starts with the original's lines.
pub fn quote(original: &Message) -> Vec<String> {
    original
        .lines
        .iter()
        .map(|line| {
            let mut quoted = format!("> {line}");
            quoted.truncate(LINE_WIDTH);
            quoted
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::galaxy::GalaxySettings;

    fn empire(slot: usize, name: &str) -> Empire {
        let mut e = Empire::new(slot, &GalaxySettings::default(), 0);
        e.name = name.into();
        e
    }

    fn text(lines: &[&str]) -> Vec<String> {
        lines.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn private_mail_reaches_its_readers_and_goes_once_deleted() {
        let mut alice = empire(0, "Gregorious");
        let mut messages = Vec::new();
        let m = Message::new(&alice, &[1, 2], None, false, text(&["Hello"]), 100);
        send(&mut messages, &mut alice, m);
        assert_eq!(inbox(&messages, 1), [0]);
        assert_eq!(inbox(&messages, 2), [0]);
        assert!(inbox(&messages, 3).is_empty());
        delete_for(&mut messages, 0, 1);
        assert!(inbox(&messages, 1).is_empty());
        assert_eq!(inbox(&messages, 2), [0]);
        delete_for(&mut messages, 0, 2);
        assert!(messages.is_empty());
    }

    #[test]
    fn public_posts_stay_up_for_their_days() {
        let mut alice = empire(0, "Gregorious");
        let mut messages = Vec::new();
        let m = Message::new(&alice, &[], Some(2), true, text(&["To all"]), 100);
        send(&mut messages, &mut alice, m);
        for slot in 0..5 {
            assert_eq!(inbox(&messages, slot), [0]);
        }
        delete_for(&mut messages, 0, 3);
        assert!(inbox(&messages, 3).is_empty());
        assert_eq!(inbox(&messages, 4), [0]);
        expire(&mut messages, 100 + 2 * SECONDS_PER_DAY - 1);
        assert_eq!(messages.len(), 1);
        expire(&mut messages, 100 + 2 * SECONDS_PER_DAY);
        assert!(messages.is_empty());
    }

    #[test]
    fn a_planted_spy_reads_one_message_per_interception() {
        let mut bob = empire(1, "Second");
        bob.intercepts[0] = 1;
        let mut messages = Vec::new();
        let m = Message::new(&bob, &[2], None, false, text(&["Secret"]), 100);
        send(&mut messages, &mut bob, m);
        assert!(messages[0].intercepted_by(0));
        assert_eq!(messages[0].addressees(), [2]);
        assert_eq!(bob.intercepts[0], 0);
        // The next one is not reported, and one to the spy's own empire is
        // not counted against it.
        bob.intercepts[0] = 1;
        let m = Message::new(&bob, &[0], None, false, text(&["Hi"]), 200);
        send(&mut messages, &mut bob, m);
        assert!(!messages[1].intercepted_by(0));
        assert_eq!(bob.intercepts[0], 1);
    }

    #[test]
    fn replies_go_to_the_author_and_optionally_the_others() {
        let alice = empire(0, "Gregorious");
        let m = Message::new(&alice, &[1, 2, 3], None, false, text(&["Hi", "all"]), 0);
        assert_eq!(reply_recipients(&m, 1, false, false), [0]);
        assert_eq!(reply_recipients(&m, 1, true, false), [0, 2, 3]);
        let mut anonymous = m.clone();
        anonymous.anonymous = true;
        assert!(reply_recipients(&anonymous, 1, false, false).is_empty());
        assert_eq!(reply_recipients(&anonymous, 1, false, true), [0]);
        assert_eq!(quote(&m), ["> Hi", "> all"]);
    }

    #[test]
    fn an_erased_empire_loses_its_mail_and_spies() {
        let mut alice = empire(0, "Gregorious");
        let mut others = vec![empire(1, "Second")];
        others[0].intercepts[2] = 4;
        let mut messages = Vec::new();
        let m = Message::new(&alice, &[2], None, false, text(&["Hi"]), 0);
        send(&mut messages, &mut alice, m);
        forget_empire(&mut messages, &mut others, 2);
        assert!(messages.is_empty());
        assert_eq!(others[0].intercepts[2], 0);
    }
}
