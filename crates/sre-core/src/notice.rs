//! News for an empire whose player is not playing: what happened to it
//! meanwhile, shown at the start of its next turn (the original's reports,
//! turn step 6).

/// What happened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeKind {
    /// "N credits were taken from you to pay for bond payoffs." (`4c47:3bc9`)
    BondPayoff {
        credits: i32,
        /// "Some of your assets had to be sold to get cash for this
        /// expense."
        assets_sold: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Notice {
    /// The empire told, by slot.
    pub recipient: usize,
    /// Seconds since the epoch.
    pub time: i64,
    pub kind: NoticeKind,
}

/// Takes the notices for `recipient` out of the list, oldest first.
pub fn take_for(notices: &mut Vec<Notice>, recipient: usize) -> Vec<Notice> {
    let mut mine: Vec<Notice> = notices
        .iter()
        .filter(|n| n.recipient == recipient)
        .copied()
        .collect();
    notices.retain(|n| n.recipient != recipient);
    mine.sort_by_key(|n| n.time);
    mine
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_empire_gets_its_own_notices_once() {
        let payoff = |recipient, time| Notice {
            recipient,
            time,
            kind: NoticeKind::BondPayoff {
                credits: 5,
                assets_sold: false,
            },
        };
        let mut notices = vec![payoff(1, 20), payoff(2, 5), payoff(1, 10)];
        let mine = take_for(&mut notices, 1);
        assert_eq!(mine, [payoff(1, 10), payoff(1, 20)]);
        assert_eq!(notices, [payoff(2, 5)]);
        assert!(take_for(&mut notices, 1).is_empty());
    }
}
