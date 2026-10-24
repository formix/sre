//! Treaties between empires (`docs/game/diplomacy.md`, segment `70d1`).
//!
//! There is no store of proposals: each pair of empires has two treaty
//! entries, `a.treaties[b]` and `b.treaties[a]`, and a pending action in
//! one of them (verified, issues #5, #6):
//!
//! - A proposes to B: the proposal is written into **B's** entry for A,
//!   status Proposed. B answers on its next turn.
//! - B accepts: both entries get the treaty, status Accepted in **A's**
//!   entry (A is told on its next turn), none in B's.
//! - B rejects: B's entry is restored from A's, status Rejected in A's.
//! - A breaks: status Broken in **B's** entry; the treaty holds until B's
//!   next turn, when both entries are cleared.

use crate::empire::Empire;
use crate::galaxy::Galaxy;
use crate::pair_mut;
use crate::treaty::{PendingAction, Treaty, TreatyKind};

/// "How many days?", 1..14.
pub const MAX_DAYS: u8 = 14;
/// "The total percentage of cruisers and soldiers can be up to 60%."
pub const MAX_CUSTOM_TOTAL: u8 = 60;

/// The soldiers % and cruisers % an ally sends, fixed for every kind but
/// the Custom Treaty (`3b7a:0884`).
pub fn fixed_defense(kind: TreatyKind) -> Option<(u8, u8)> {
    match kind {
        TreatyKind::NoRelations | TreatyKind::NeutralityPeace | TreatyKind::FreeTrade => {
            Some((0, 0))
        }
        TreatyKind::MinorAlliance => Some((20, 20)),
        TreatyKind::ArmedDefense => Some((60, 0)),
        TreatyKind::CruiserProtection => Some((0, 60)),
        TreatyKind::TotalDefense => Some((40, 40)),
        TreatyKind::Custom => None,
    }
}

/// The kinds that send troops to an ally under attack.
// RE-CHECK(flow): a Custom Treaty counts as a defense treaty whatever its
// percentages [orig 70d1:03bd]
pub fn is_defense(kind: TreatyKind) -> bool {
    !matches!(
        kind,
        TreatyKind::NoRelations | TreatyKind::NeutralityPeace | TreatyKind::FreeTrade
    )
}

/// Why a proposal cannot be made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProposalError {
    /// "You cannot get a defense treaty while you are the Weapons Master!"
    YouAreWeaponsMaster,
    /// "X is the Weapons Master; you cannot get a defense treaty with
    /// today's Weapons Master."
    PartnerIsWeaponsMaster,
    /// Days out of 1..14, or a Custom Treaty above 60 % in all.
    BadTerms,
}

/// What a new proposal would replace ("Replace previous actions").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Conflict {
    /// "You have already proposed a <kind> for N turns to X!"
    AlreadyProposed(Treaty),
    /// "You have sent word that you would like to break a treaty!"
    BreakSent,
    /// "You already have a <kind> for N turns with X!"
    AlreadyHave(Treaty),
}

/// The checks before proposing `kind` to `partner` (`70d1:03bd`). `Ok`
/// carries what the proposal would replace, if anything.
pub fn check_proposal(
    galaxy: &Galaxy,
    me: &Empire,
    partner: &Empire,
    kind: TreatyKind,
) -> Result<Option<Conflict>, ProposalError> {
    if is_defense(kind) {
        if galaxy.weapons_master == Some(me.number) {
            return Err(ProposalError::YouAreWeaponsMaster);
        }
        if galaxy.weapons_master == Some(partner.number) {
            return Err(ProposalError::PartnerIsWeaponsMaster);
        }
    }
    let waiting = partner.treaties[me.number];
    Ok(match waiting.pending {
        PendingAction::Proposed => Some(Conflict::AlreadyProposed(waiting)),
        PendingAction::Broken => Some(Conflict::BreakSent),
        _ => {
            let current = me.treaties[partner.number];
            (current.kind == kind && kind != TreatyKind::NoRelations)
                .then_some(Conflict::AlreadyHave(current))
        }
    })
}

/// The treaty proposed: `soldiers` and `cruisers` only count for a
/// Custom Treaty; the other kinds have fixed percentages.
pub fn terms(
    kind: TreatyKind,
    days: u8,
    soldiers: u8,
    cruisers: u8,
) -> Result<Treaty, ProposalError> {
    if !(1..=MAX_DAYS).contains(&days) || kind == TreatyKind::NoRelations {
        return Err(ProposalError::BadTerms);
    }
    let (soldiers_percent, cruisers_percent) = match fixed_defense(kind) {
        Some(fixed) => fixed,
        None if u16::from(soldiers) + u16::from(cruisers) <= u16::from(MAX_CUSTOM_TOTAL) => {
            (soldiers, cruisers)
        }
        None => return Err(ProposalError::BadTerms),
    };
    Ok(Treaty {
        days_left: days,
        kind,
        pending: PendingAction::None,
        cruisers_percent,
        soldiers_percent,
    })
}

/// Sends the proposal (`70d1:0a10`): written into the partner's entry for
/// the proposer, replacing any action waiting there.
pub fn propose(me: &Empire, partner: &mut Empire, treaty: Treaty) {
    partner.treaties[me.number] = Treaty {
        pending: PendingAction::Proposed,
        ..treaty
    };
}

/// The proposals waiting for `me`'s answer, by proposer slot.
pub fn proposals(me: &Empire) -> Vec<(usize, Treaty)> {
    me.treaties
        .iter()
        .enumerate()
        .filter(|(_, t)| t.pending == PendingAction::Proposed)
        .map(|(slot, t)| (slot, *t))
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// "Treaty Accepted"; `neutrality` when the Weapons Master's defense
    /// treaty was changed ("Because you are the Weapons Master, the treaty
    /// has been changed to Neutrality.").
    Accepted { treaty: Treaty, neutrality: bool },
    /// "Treaty Rejected"
    Rejected,
}

/// Answers the proposal from `proposer` (`70d1:1ddf`, `70d1:2463`,
/// `70d1:25b5`). `me` and `proposer` are indexes in `empires`.
pub fn answer(
    galaxy: &Galaxy,
    empires: &mut [Empire],
    me: usize,
    proposer: usize,
    accept: bool,
) -> Answer {
    let (mine, theirs) = pair_mut(empires, me, proposer);
    let (my_slot, their_slot) = (mine.number, theirs.number);
    if !accept {
        // RE-CHECK(flow): the receiver's entry is copied back from the
        // proposer's (70d1:26dd), not tested [orig 70d1:25b5]
        mine.treaties[their_slot] = Treaty {
            pending: PendingAction::None,
            ..theirs.treaties[my_slot]
        };
        theirs.treaties[my_slot].pending = PendingAction::Rejected;
        return Answer::Rejected;
    }
    let mut treaty = Treaty {
        pending: PendingAction::None,
        ..mine.treaties[their_slot]
    };
    let neutrality = galaxy.weapons_master == Some(my_slot) && is_defense(treaty.kind);
    if neutrality {
        treaty.kind = TreatyKind::NeutralityPeace;
        treaty.soldiers_percent = 0;
        treaty.cruisers_percent = 0;
    }
    mine.treaties[their_slot] = treaty;
    theirs.treaties[my_slot] = Treaty {
        pending: PendingAction::Accepted,
        ..treaty
    };
    Answer::Accepted { treaty, neutrality }
}

/// News waiting for `me` from the others' answers and breaks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reply {
    /// "X accepts the <treaty> (S%/C%)."
    Accepted { from: usize, treaty: Treaty },
    /// "X rejects the ... proposal."
    Rejected { from: usize },
    /// "X has dishonorably broken a treaty with you!": both entries are
    /// cleared (verified, issue #6).
    Broken { from: usize },
}

/// Takes the replies for the empire at index `me` (turn step 4), clearing
/// them; a break clears both sides' entries.
pub fn take_replies(empires: &mut [Empire], me: usize) -> Vec<Reply> {
    let my_slot = empires[me].number;
    let mut replies = Vec::new();
    for other in 0..empires.len() {
        if other == me {
            continue;
        }
        let other_slot = empires[other].number;
        let (mine, theirs) = pair_mut(empires, me, other);
        let entry = &mut mine.treaties[other_slot];
        match entry.pending {
            PendingAction::Accepted => {
                entry.pending = PendingAction::None;
                replies.push(Reply::Accepted {
                    from: other_slot,
                    treaty: *entry,
                });
            }
            PendingAction::Rejected => {
                entry.pending = PendingAction::None;
                replies.push(Reply::Rejected { from: other_slot });
            }
            PendingAction::Broken => {
                *entry = Treaty::default();
                theirs.treaties[my_slot] = Treaty::default();
                replies.push(Reply::Broken { from: other_slot });
            }
            PendingAction::None | PendingAction::Proposed => {}
        }
    }
    replies
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Break {
    /// "You have no relations with X!"
    NoRelations,
    /// "You have already sent word that you wish to break the treaty!"
    AlreadySent,
    /// "You send word that you wish to break the treaty."
    Sent,
}

/// Breaks the treaty with `partner` (`70d1:1139`): the partner learns it
/// on its next turn; until then the treaty holds. No other penalty.
pub fn break_treaty(me: &Empire, partner: &mut Empire) -> Break {
    let waiting = &mut partner.treaties[me.number];
    if waiting.pending == PendingAction::Broken {
        return Break::AlreadySent;
    }
    if me.treaties[partner.number].kind == TreatyKind::NoRelations {
        return Break::NoRelations;
    }
    waiting.pending = PendingAction::Broken;
    Break::Sent
}

/// The proposal `me` sent and `partner` has not answered, if any ("You have
/// proposed a <kind> to X.  Do you wish to cancel the proposal").
pub fn proposal_to(me: &Empire, partner: &Empire) -> Option<Treaty> {
    let waiting = partner.treaties[me.number];
    (waiting.pending == PendingAction::Proposed).then_some(waiting)
}

/// Withdraws that proposal: the partner's entry gets the treaty in force
/// back.
pub fn cancel_proposal(me: &Empire, partner: &mut Empire) {
    partner.treaties[me.number] = Treaty {
        pending: PendingAction::None,
        ..me.treaties[partner.number]
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::galaxy::GalaxySettings;
    use crate::samples;

    fn galaxy() -> Galaxy {
        Galaxy::new("Test".into(), GalaxySettings::default(), 70_000, 100, 0)
    }

    fn two() -> Vec<Empire> {
        let a = samples::turn5();
        let mut b = samples::turn5();
        b.number = 1;
        vec![a, b]
    }

    #[test]
    fn a_custom_treaty_proposed_and_accepted_as_in_issue_5() {
        // The second empire (slot 1) proposes 14 days, 10 % / 10 %.
        let mut e = two();
        let g = galaxy();
        let treaty = terms(TreatyKind::Custom, 14, 10, 10).unwrap();
        assert_eq!(
            check_proposal(&g, &e[1], &e[0], TreatyKind::Custom),
            Ok(None)
        );
        let (a, b) = pair_mut(&mut e, 0, 1);
        propose(b, a, treaty);
        // Only the receiver's entry for the proposer changes: status 1.
        assert_eq!(e[0].treaties[1].pending, PendingAction::Proposed);
        assert_eq!(e[0].treaties[1].days_left, 14);
        assert_eq!(e[1].treaties[0], Treaty::default());
        assert_eq!(proposals(&e[0]), [(1, e[0].treaties[1])]);

        let answer = answer(&g, &mut e, 0, 1, true);
        assert!(matches!(
            answer,
            Answer::Accepted {
                neutrality: false,
                ..
            }
        ));
        // Both entries hold the treaty; status 3 in the proposer's.
        assert_eq!(e[1].treaties[0].pending, PendingAction::Accepted);
        assert_eq!(e[0].treaties[1].pending, PendingAction::None);
        assert_eq!(
            (e[0].treaties[1].kind, e[0].treaties[1].soldiers_percent),
            (TreatyKind::Custom, 10)
        );
        // The proposer's next turn: "test accepts the Custom Treaty".
        let replies = take_replies(&mut e, 1);
        assert!(matches!(replies[..], [Reply::Accepted { from: 0, .. }]));
        assert_eq!(e[1].treaties[0].pending, PendingAction::None);
        assert!(take_replies(&mut e, 1).is_empty());
    }

    #[test]
    fn a_rejection_restores_the_old_treaty() {
        let mut e = two();
        let g = galaxy();
        let trade = terms(TreatyKind::FreeTrade, 5, 0, 0).unwrap();
        e[0].treaties[1] = trade;
        e[1].treaties[0] = trade;
        let (a, b) = pair_mut(&mut e, 0, 1);
        propose(a, b, terms(TreatyKind::TotalDefense, 3, 0, 0).unwrap());
        assert_eq!(answer(&g, &mut e, 1, 0, false), Answer::Rejected);
        assert_eq!(e[1].treaties[0], trade);
        assert_eq!(e[0].treaties[1].pending, PendingAction::Rejected);
        assert_eq!(take_replies(&mut e, 0), [Reply::Rejected { from: 1 }]);
        assert_eq!(e[0].treaties[1], trade);
    }

    #[test]
    fn breaking_waits_for_the_partner_then_clears_both_as_in_issue_6() {
        let mut e = two();
        let custom = terms(TreatyKind::Custom, 14, 10, 10).unwrap();
        e[0].treaties[1] = custom;
        e[1].treaties[0] = custom;
        let (a, b) = pair_mut(&mut e, 0, 1);
        assert_eq!(break_treaty(b, a), Break::Sent);
        assert_eq!(break_treaty(b, a), Break::AlreadySent);
        // The treaty still holds on both sides.
        assert_eq!(e[1].treaties[0].kind, TreatyKind::Custom);
        assert_eq!(e[0].treaties[1].pending, PendingAction::Broken);
        assert_eq!(take_replies(&mut e, 0), [Reply::Broken { from: 1 }]);
        assert_eq!(e[0].treaties[1], Treaty::default());
        assert_eq!(e[1].treaties[0], Treaty::default());
        let (a, b) = pair_mut(&mut e, 0, 1);
        assert_eq!(break_treaty(a, b), Break::NoRelations);
    }

    #[test]
    fn the_weapons_master_gets_no_defense_treaty() {
        let mut e = two();
        let mut g = galaxy();
        g.weapons_master = Some(0);
        assert_eq!(
            check_proposal(&g, &e[0], &e[1], TreatyKind::MinorAlliance),
            Err(ProposalError::YouAreWeaponsMaster)
        );
        assert_eq!(
            check_proposal(&g, &e[1], &e[0], TreatyKind::ArmedDefense),
            Err(ProposalError::PartnerIsWeaponsMaster)
        );
        assert_eq!(
            check_proposal(&g, &e[1], &e[0], TreatyKind::FreeTrade),
            Ok(None)
        );
        // Accepted by a Master who became one meanwhile: Neutrality.
        let (a, b) = pair_mut(&mut e, 0, 1);
        propose(b, a, terms(TreatyKind::TotalDefense, 7, 0, 0).unwrap());
        let Answer::Accepted { treaty, neutrality } = answer(&g, &mut e, 0, 1, true) else {
            panic!("rejected");
        };
        assert!(neutrality);
        assert_eq!(
            (treaty.kind, treaty.soldiers_percent, treaty.days_left),
            (TreatyKind::NeutralityPeace, 0, 7)
        );
    }

    #[test]
    fn one_pending_action_per_pair() {
        let mut e = two();
        let g = galaxy();
        let (a, b) = pair_mut(&mut e, 0, 1);
        propose(a, b, terms(TreatyKind::FreeTrade, 4, 0, 0).unwrap());
        assert!(matches!(
            check_proposal(&g, &e[0], &e[1], TreatyKind::NeutralityPeace),
            Ok(Some(Conflict::AlreadyProposed(_)))
        ));
        assert_eq!(
            proposal_to(&e[0], &e[1]).unwrap().kind,
            TreatyKind::FreeTrade
        );
        let (a, b) = pair_mut(&mut e, 0, 1);
        cancel_proposal(a, b);
        assert_eq!(e[1].treaties[0], Treaty::default());
        e[0].treaties[1] = terms(TreatyKind::FreeTrade, 4, 0, 0).unwrap();
        assert!(matches!(
            check_proposal(&g, &e[0], &e[1], TreatyKind::FreeTrade),
            Ok(Some(Conflict::AlreadyHave(_)))
        ));
    }

    #[test]
    fn treaty_terms() {
        let t = terms(TreatyKind::ArmedDefense, 14, 0, 0).unwrap();
        assert_eq!((t.soldiers_percent, t.cruisers_percent), (60, 0));
        let t = terms(TreatyKind::Custom, 1, 50, 10).unwrap();
        assert_eq!((t.soldiers_percent, t.cruisers_percent), (50, 10));
        assert_eq!(
            terms(TreatyKind::Custom, 1, 50, 11),
            Err(ProposalError::BadTerms)
        );
        assert_eq!(
            terms(TreatyKind::FreeTrade, 15, 0, 0),
            Err(ProposalError::BadTerms)
        );
        assert_eq!(
            terms(TreatyKind::FreeTrade, 0, 0, 0),
            Err(ProposalError::BadTerms)
        );
    }
}
