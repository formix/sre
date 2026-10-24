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
    /// A conventional invasion (`3f61:00cb`): the report depends on the
    /// battle's score.
    Invaded {
        by: usize,
        score: i32,
        planets: i32,
        credits: i32,
        soldiers: i32,
        defense_stations: i32,
        heavy_cruisers: i32,
        light_cruisers: i32,
    },
    /// Troops sent to help an ally, and what they lost.
    AllyDefended {
        ally: usize,
        attacker: usize,
        soldiers: i32,
        heavy_cruisers: i32,
    },
    /// A guerilla ambush; `by` is `None` when it succeeded and stayed
    /// anonymous.
    Ambushed { by: Option<usize>, soldiers: i32 },
    /// "You lost N planets in a Nuclear Attack from X"
    Nuked { by: usize, planets: i32 },
    /// Chemical warfare: the people killed, or the attacker's own when the
    /// victim's agents sabotaged the weapon.
    Gassed {
        by: usize,
        killed: i32,
        sabotaged: bool,
    },
    /// "A psionic weapon from X devastated your population."
    Psionic { by: usize },
    /// A covert agent of `by` was caught in this empire ("A covert agent
    /// from X was caught spying on your empire and was terminated!"); for a
    /// set-up, `framed` is the empire it tried to blame.
    CovertCaught {
        by: usize,
        operation: crate::covert::Operation,
        framed: Option<usize>,
    },
    /// "A covert agent from X was caught trying to intercept your messages
    /// and was killed!"
    InterceptCaught { by: usize },
    /// "A covert agent from X was caught trying to bribe your covert agent
    /// and was shot!"
    BribeCaught { by: usize },
    /// "A bomb blew up food supplies!" (anonymous)
    FoodBombed { megatons: i32 },
    /// The outcome of a mission this empire sent, resolved at the target's
    /// turn.
    MissionResult {
        target: usize,
        operation: crate::covert::Operation,
        framed: Option<usize>,
        success: bool,
        /// Soldiers dissented, effectiveness lost or ransom taken.
        amount: i32,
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

/// An empire left the galaxy: its notices go, and so do the mentions of it
/// that can no longer be named.
pub fn forget_empire(notices: &mut Vec<Notice>, slot: usize) {
    notices.retain(|n| n.recipient != slot);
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
        forget_empire(&mut notices, 2);
        assert!(notices.is_empty());
    }
}
