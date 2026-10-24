//! Diplomacy (Galaxy Menu, `70d1:0000`) and the treaty news of turn step 4
//! (`70d1:1ddf`; `docs/game/diplomacy.md`).

use sre_core::diplomacy::{self, Answer, Break, Conflict, ProposalError, Reply};
use sre_core::pair_mut;
use sre_core::treaty::{PendingAction, Treaty, TreatyKind};
use sre_ui::format::color;
use sre_ui::i18n::name;
use sre_ui::{Term, t};

use crate::error::Result;
use crate::session::Session;

/// The treaty kinds that can be proposed, in the menu's order.
const KINDS: [TreatyKind; 7] = [
    TreatyKind::NeutralityPeace,
    TreatyKind::FreeTrade,
    TreatyKind::MinorAlliance,
    TreatyKind::ArmedDefense,
    TreatyKind::CruiserProtection,
    TreatyKind::TotalDefense,
    TreatyKind::Custom,
];

/// The original's names (`DS:1ca9`, resources `Treaty.*`).
pub fn kind_name(kind: TreatyKind) -> String {
    match kind {
        TreatyKind::NoRelations => t!("treaty-none"),
        TreatyKind::NeutralityPeace => t!("treaty-neutrality"),
        TreatyKind::FreeTrade => t!("treaty-free-trade"),
        TreatyKind::MinorAlliance => t!("treaty-minor-alliance"),
        TreatyKind::ArmedDefense => t!("treaty-armed-defense"),
        TreatyKind::CruiserProtection => t!("treaty-cruiser-protection"),
        TreatyKind::TotalDefense => t!("treaty-total-defense"),
        TreatyKind::Custom => t!("treaty-custom"),
    }
}

/// "Custom Treaty (10%/10%)", as in "test accepts the Custom Treaty
/// (10%/10%)." (issue #5): the name, and the percentages of a treaty that
/// has some (the " (", "%/", "%)" after the names at `DS:1ca9`).
// RE-CHECK(string): when the original adds the percentages [orig 70d1:1ddf]
fn treaty_name(treaty: &Treaty) -> String {
    let kind = kind_name(treaty.kind);
    if treaty.soldiers_percent > 0 || treaty.cruisers_percent > 0 {
        t!(
            "treaty-with-percent",
            treaty = kind,
            soldiers = treaty.soldiers_percent,
            cruisers = treaty.cruisers_percent
        )
    } else {
        kind
    }
}

fn menu_entry(key: char, label: &str) -> String {
    format!(
        "{}[{key}] {}{label}{}",
        color::MENU_KEY,
        color::MENU_ITEM,
        color::NORMAL
    )
}

impl<T: Term> Session<'_, T> {
    /// Another empire, chosen by its letter (as on the scores); `None` for
    /// none.
    pub(crate) fn choose_empire(&mut self, prompt: &str) -> Result<Option<usize>> {
        self.choose_empire_where(prompt, |_| true)
    }

    /// The same among the empires `keep` accepts.
    pub(crate) fn choose_empire_where(
        &mut self,
        prompt: &str,
        keep: impl Fn(&sre_core::empire::Empire) -> bool,
    ) -> Result<Option<usize>> {
        let me = self.empire().number;
        let others: Vec<(char, usize, String)> = self
            .empires
            .iter()
            .filter(|e| e.number != me && keep(e))
            .map(|e| (char::from(b'A' + e.number as u8), e.number, e.name.clone()))
            .collect();
        if others.is_empty() {
            // Other empires there are, but none can be chosen.
            let anyone = self.empires.iter().any(|e| e.number != me);
            self.console.line(&if anyone {
                t!("choose-empire-none-allowed")
            } else {
                t!("choose-empire-none")
            });
            return Ok(None);
        }
        for (letter, _, empire) in &others {
            self.console.line(&menu_entry(*letter, empire));
        }
        let keys: String = others.iter().map(|(l, _, _)| *l).chain(['Q']).collect();
        let key = self.console.ask_choice(prompt, &keys, b'Q')?;
        Ok(others
            .iter()
            .find(|(l, _, _)| *l == char::from(key))
            .map(|(_, slot, _)| *slot))
    }

    fn position(&self, slot: usize) -> usize {
        self.empires
            .iter()
            .position(|e| e.number == slot)
            .expect("an empire of the galaxy")
    }

    /// The Galaxy Menu's Diplomacy (`62b0:21a5`): the news first, then the
    /// menu. Every change is saved at once.
    pub(crate) fn diplomacy(&mut self) -> Result<()> {
        self.treaty_news()?;
        self.save_all()?;
        loop {
            self.console.newline();
            self.console.title(&t!("diplomacy-title"));
            for (key, label) in [
                ('V', t!("diplomacy-view")),
                ('P', t!("diplomacy-propose")),
                ('B', t!("diplomacy-break")),
                ('Q', t!("diplomacy-quit")),
            ] {
                self.console.line(&menu_entry(key, &label));
            }
            match self
                .console
                .ask_choice(&t!("diplomacy-which"), "VPBQ", b'Q')?
            {
                b'V' => self.view_relations(),
                b'P' => self.propose()?,
                b'B' => self.break_off()?,
                _ => return Ok(()),
            }
        }
    }

    /// "Relations with other empires" (`70d1:17b1`).
    fn view_relations(&mut self) {
        let index = self.index();
        self.show_relations(index);
    }

    /// The relations of the empire at `index` (also what an infiltrated spy
    /// reports, "Diplomatic Status").
    pub(crate) fn show_relations(&mut self, index: usize) {
        let me = self.empires[index].number;
        self.console.newline();
        self.console.title(&t!("relations-title"));
        let mut any = false;
        for other in self.empires.iter().filter(|e| e.number != me) {
            let entry = self.empires[index].treaties[other.number];
            let sent = other.treaties[me].pending;
            if entry == Treaty::default() && sent == PendingAction::None {
                continue;
            }
            any = true;
            let state = match (entry.pending, sent) {
                (PendingAction::Proposed, _) => t!("relations-proposed-to-you"),
                (PendingAction::Accepted, _) => t!("relations-accepted"),
                (PendingAction::Rejected, _) => t!("relations-rejected"),
                (PendingAction::Broken, _) => t!("relations-broken"),
                (_, PendingAction::Proposed) => t!("relations-proposed"),
                (_, PendingAction::Broken) => t!("relations-broken"),
                _ => String::new(),
            };
            let line = t!(
                "relations-entry",
                empire = name(&other.name),
                treaty = treaty_name(&entry),
                days = entry.days_left
            );
            self.console.line(&if state.is_empty() {
                line
            } else {
                format!("{line}  {state}")
            });
        }
        if !any {
            self.console.line(&t!("relations-none"));
        }
    }

    /// "Propose Other Treaty" (`70d1:03bd`, `70d1:0a10`).
    fn propose(&mut self) -> Result<()> {
        let Some(partner_slot) = self.choose_empire(&t!("diplomacy-to-whom"))? else {
            return Ok(());
        };
        for (i, kind) in KINDS.iter().enumerate() {
            let key = char::from(b'1' + i as u8);
            self.console.line(&menu_entry(key, &kind_name(*kind)));
        }
        let key = self
            .console
            .ask_choice(&t!("diplomacy-which-treaty"), "1234567Q", b'Q')?;
        if key == b'Q' {
            return Ok(());
        }
        let kind = KINDS[usize::from(key - b'1')];
        let (me, partner) = (self.index(), self.position(partner_slot));
        let partner_name = name(&self.empires[partner].name);
        match diplomacy::check_proposal(
            &self.galaxy,
            &self.empires[me],
            &self.empires[partner],
            kind,
        ) {
            Err(ProposalError::YouAreWeaponsMaster) => {
                self.console.line(&t!("diplomacy-you-weapons-master"));
                return Ok(());
            }
            Err(_) => {
                self.console.line(&t!(
                    "diplomacy-partner-weapons-master",
                    empire = partner_name
                ));
                return Ok(());
            }
            Ok(Some(conflict)) => {
                self.console.line(&match conflict {
                    Conflict::AlreadyProposed(t) => t!(
                        "diplomacy-already-proposed",
                        treaty = treaty_name(&t),
                        days = t.days_left,
                        empire = partner_name.clone()
                    ),
                    Conflict::BreakSent => t!("diplomacy-break-sent"),
                    Conflict::AlreadyHave(t) => t!(
                        "diplomacy-already-have",
                        treaty = treaty_name(&t),
                        days = t.days_left,
                        empire = partner_name.clone()
                    ),
                });
                if !self.console.ask_yes_no(&t!("diplomacy-replace"), false)? {
                    return Ok(());
                }
            }
            Ok(None) => {}
        }
        let days = self.console.ask_amount(
            &t!("diplomacy-days", max = diplomacy::MAX_DAYS),
            diplomacy::MAX_DAYS.into(),
            diplomacy::MAX_DAYS.into(),
        )? as u8;
        let (mut soldiers, mut cruisers) = (0, 0);
        if kind == TreatyKind::Custom {
            self.console.line(&t!("diplomacy-custom-help"));
            let max = diplomacy::MAX_CUSTOM_TOTAL;
            soldiers = self
                .console
                .ask_amount(&t!("diplomacy-custom-soldiers"), 0, max.into())?
                as u8;
            cruisers = self.console.ask_amount(
                &t!("diplomacy-custom-cruisers"),
                0,
                (max - soldiers).into(),
            )? as u8;
        }
        let Ok(treaty) = diplomacy::terms(kind, days.max(1), soldiers, cruisers) else {
            return Ok(());
        };
        self.console.line(&t!(
            "diplomacy-provides",
            soldiers = treaty.soldiers_percent,
            cruisers = treaty.cruisers_percent
        ));
        let (mine, theirs) = pair_mut(&mut self.empires, me, partner);
        diplomacy::propose(mine, theirs, treaty);
        self.console.line(&t!(
            "diplomacy-proposed",
            treaty = kind_name(kind),
            days = treaty.days_left
        ));
        self.save_all()
    }

    /// "Break Treaty" (`70d1:1139`).
    fn break_off(&mut self) -> Result<()> {
        let Some(partner_slot) = self.choose_empire(&t!("diplomacy-to-whom"))? else {
            return Ok(());
        };
        let (me, partner) = (self.index(), self.position(partner_slot));
        let partner_name = name(&self.empires[partner].name);
        if let Some(proposal) = diplomacy::proposal_to(&self.empires[me], &self.empires[partner]) {
            let question = t!(
                "diplomacy-cancel-proposal",
                treaty = treaty_name(&proposal),
                empire = partner_name
            );
            if self.console.ask_yes_no(&question, false)? {
                let (mine, theirs) = pair_mut(&mut self.empires, me, partner);
                diplomacy::cancel_proposal(mine, theirs);
                self.save_all()?;
            }
            return Ok(());
        }
        let (mine, theirs) = pair_mut(&mut self.empires, me, partner);
        let result = diplomacy::break_treaty(mine, theirs);
        self.console.line(&match result {
            Break::NoRelations => t!("diplomacy-no-relations", empire = partner_name),
            Break::AlreadySent => t!("diplomacy-already-broken"),
            Break::Sent => t!("diplomacy-break-word"),
        });
        if result == Break::Sent {
            self.save_all()?;
        }
        Ok(())
    }

    /// The answers and breaks of the others, then the proposals to answer
    /// (`70d1:1ddf`).
    pub(crate) fn treaty_news(&mut self) -> Result<()> {
        let me = self.index();
        for reply in diplomacy::take_replies(&mut self.empires, me) {
            let line = match reply {
                Reply::Accepted { from, treaty } => t!(
                    "treaty-accepted-by",
                    empire = self.empire_name(from),
                    treaty = treaty_name(&treaty)
                ),
                Reply::Rejected { from } => {
                    t!("treaty-rejected-by", empire = self.empire_name(from))
                }
                Reply::Broken { from } => t!("treaty-broken-by", empire = self.empire_name(from)),
            };
            self.console.line(&line);
        }
        for (from, treaty) in diplomacy::proposals(&self.empires[me]) {
            self.console.newline();
            self.console.line(&t!(
                "treaty-proposal",
                empire = self.empire_name(from),
                treaty = kind_name(treaty.kind),
                days = treaty.days_left
            ));
            self.console.line(&t!(
                "treaty-involves",
                soldiers = treaty.soldiers_percent,
                cruisers = treaty.cruisers_percent
            ));
            let accept = self.console.ask_yes_no(&t!("treaty-accept"), true)?;
            let proposer = self.position(from);
            match diplomacy::answer(&self.galaxy, &mut self.empires, me, proposer, accept) {
                Answer::Accepted { neutrality, .. } => {
                    self.console.line(&t!("treaty-accepted"));
                    if neutrality {
                        self.console.line(&t!("treaty-made-neutrality"));
                    }
                }
                Answer::Rejected => self.console.line(&t!("treaty-rejected")),
            }
        }
        Ok(())
    }
}
