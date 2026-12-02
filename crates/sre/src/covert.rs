//! Covert operations, turn step 14 (`409b:0a6d`; `docs/game/attacks.md`),
//! and the missions that arrive at the target's turn (`4c47:32f1`).

use sre_core::covert::{
    self, Bombing, Bribe, Chance, InsurgentAid, Limit, Mission, Operation, Outcome, Refusal,
};
use sre_core::news::{self, NewsKind};
use sre_core::notice::{Notice, NoticeKind};
use sre_core::pair_mut;
use sre_ui::format::color;
use sre_ui::i18n::name;
use sre_ui::{Term, t};

use crate::error::Result;
use crate::screens;
use crate::session::Session;

fn menu_entry(key: char, label: &str) -> String {
    format!(
        "{}[{key}] {}{label}{}",
        color::MENU_KEY,
        color::MENU_ITEM,
        color::NORMAL
    )
}

fn operation_name(op: Operation) -> String {
    match op {
        Operation::Spy => t!("covert-spy"),
        Operation::InsurgentAid => t!("covert-insurgent-aid"),
        Operation::SetUp => t!("covert-set-up"),
        Operation::Dissension => t!("covert-dissension"),
        Operation::Demoralize => t!("covert-demoralize"),
        Operation::Bombing => t!("covert-bombing"),
        Operation::Infiltration => t!("covert-infiltration"),
        Operation::Hostages => t!("covert-hostages"),
        Operation::Bribe => t!("covert-bribe"),
    }
}

fn chance_word(chance: Chance) -> String {
    match chance {
        Chance::Nonexistent => t!("chance-nonexistent"),
        Chance::VerySlim => t!("chance-very-slim"),
        Chance::Slim => t!("chance-slim"),
        Chance::Unfavorable => t!("chance-unfavorable"),
        Chance::Fair => t!("chance-fair"),
        Chance::Favorable => t!("chance-favorable"),
        Chance::Good => t!("chance-good"),
        Chance::FairlyGood => t!("chance-fairly-good"),
        Chance::AlmostCertain => t!("chance-almost-certain"),
    }
}

/// The insurgency words of the status screen.
fn violence_word(level: i16) -> String {
    match level {
        0 => t!("violence-0"),
        1 => t!("violence-1"),
        2 => t!("violence-2"),
        3 => t!("violence-3"),
        4 => t!("violence-4"),
        5 => t!("violence-5"),
        6 => t!("violence-6"),
        _ => t!("violence-7"),
    }
}

impl<T: Term> Session<'_, T> {
    fn notify(&mut self, recipient: usize, kind: NoticeKind) {
        self.notices.push(Notice {
            recipient,
            time: self.now,
            kind,
        });
    }

    /// Turn step 14: "Covert Operations", until the player quits.
    pub(crate) fn covert_menu(&mut self) -> Result<()> {
        loop {
            let me = self.index();
            let (money, agents) = (self.empires[me].money, self.empires[me].agents);
            // Without agents there is no menu, and it closes once the last
            // agent is lost (`409b:0a6d` returns when agents `+0x22B` <= 0).
            if agents <= 0 {
                return Ok(());
            }
            self.console.newline();
            self.console.title(&t!("covert-title"));
            for (i, op) in Operation::ALL.into_iter().enumerate() {
                let key = char::from(b'1' + i as u8);
                self.console.line(&menu_entry(key, &operation_name(op)));
            }
            self.console.line(&menu_entry('Q', &t!("covert-quit")));
            let prompt = t!("covert-you-have", money = money, agents = agents);
            let key = self.console.ask_choice(&prompt, "123456789Q", b'Q')?;
            if key == b'Q' {
                return Ok(());
            }
            let op = Operation::ALL[usize::from(key - b'1')];
            let mut intercept = false;
            if op == Operation::Infiltration {
                self.console.title(&t!("infiltration-title"));
                self.console
                    .line(&menu_entry('I', &t!("infiltration-intercept")));
                self.console
                    .line(&menu_entry('D', &t!("infiltration-status")));
                let which = self.console.ask_choice(&t!("covert-which"), "IDQ", b'Q')?;
                if which == b'Q' {
                    continue;
                }
                intercept = which == b'I';
            }
            // A set-up names the "attacker" first, then the "defender" who
            // will believe it was attacked (the target).
            let framed = if op == Operation::SetUp {
                let Some(framed) = self.choose_empire(&t!("covert-set-up-attacker"))? else {
                    continue;
                };
                Some(framed)
            } else {
                None
            };
            let prompt = if op == Operation::SetUp {
                t!("covert-set-up-defender")
            } else {
                t!("covert-whom")
            };
            // Only spying and infiltration may target an empire with a
            // treaty (`409b:033d`).
            let me = self.index();
            let mine = self.empires[me].clone();
            let Some(target_slot) = self.choose_empire_where(&prompt, |e| {
                !op.spares_treaties() || !covert::treaty_shields(&mine, e.number)
            })?
            else {
                continue;
            };
            if framed == Some(target_slot) {
                self.console.line(&t!("covert-no-sense"));
                continue;
            }
            self.operation(op, target_slot, framed, intercept)?;
        }
    }

    /// One operation; `intercept` picks Infiltration's "Intercept Messages"
    /// over "Diplomatic Status".
    fn operation(
        &mut self,
        op: Operation,
        target_slot: usize,
        framed: Option<usize>,
        intercept: bool,
    ) -> Result<()> {
        let me = self.index();
        let target = self
            .empires
            .iter()
            .position(|e| e.number == target_slot)
            .expect("a target of the galaxy");
        match covert::check(&self.empires[me], target_slot, op) {
            Err(Refusal::CannotAfford) => {
                self.console.line(&t!("covert-cannot-afford"));
                return Ok(());
            }
            Err(Refusal::NoAgents) => {
                self.console.line(&t!("covert-no-agents"));
                return Ok(());
            }
            Err(Refusal::AlreadyDone(Limit::Once)) => {
                self.console.line(&t!("covert-already-once"));
                return Ok(());
            }
            Err(Refusal::AlreadyDone(_)) => {
                self.console.line(&t!("covert-already"));
                return Ok(());
            }
            Ok(()) => {}
        }
        let chance = covert::chance(&self.empires[me], &self.empires[target]);
        self.console
            .line(&t!("covert-chance", chance = name(&chance_word(chance))));
        if !self.console.ask_yes_no(&t!("covert-continue"), true)? {
            return Ok(());
        }
        let my_slot = self.empires[me].number;
        let target_name = name(&self.empires[target].name);
        let caught = |op, framed| NoticeKind::CovertCaught {
            by: my_slot,
            operation: op,
            framed,
        };
        {
            let (mine, theirs) = pair_mut(&mut self.empires, me, target);
            covert::pay(mine, theirs, op);
        }
        match op {
            Operation::Spy => {
                let (mine, theirs) = pair_mut(&mut self.empires, me, target);
                if covert::spy(mine, theirs, &mut self.rng) {
                    self.console.line(&t!("covert-spy-success"));
                    let view = self.empires[target].clone();
                    let turns = sre_core::turn::turns_left(&view);
                    screens::status(&mut self.console, &view, turns);
                } else {
                    self.console.line(&t!("covert-executed"));
                    self.notify(target_slot, caught(op, None));
                }
            }
            Operation::InsurgentAid => {
                let (mine, theirs) = pair_mut(&mut self.empires, me, target);
                match covert::insurgent_aid(mine, theirs, &mut self.rng) {
                    InsurgentAid::AlreadyTop => {
                        let state = name(&violence_word(7));
                        self.console.line(&t!("covert-already-top", state = state));
                    }
                    InsurgentAid::Raised(level) => {
                        let state = name(&violence_word(level));
                        self.console.line(&t!(
                            "covert-insurgency-raised",
                            empire = target_name,
                            state = state
                        ));
                    }
                    InsurgentAid::Caught => {
                        self.console.line(&t!("covert-executed"));
                        self.notify(target_slot, caught(op, None));
                        if news::FAILED_COVERT_OPS {
                            let by = self.empires[me].name.clone();
                            let target = self.empires[target].name.clone();
                            self.news(NewsKind::CaughtInsurgents { by, target });
                        }
                    }
                }
            }
            Operation::Bombing => {
                let (mine, theirs) = pair_mut(&mut self.empires, me, target);
                match covert::bombing(mine, theirs, &mut self.rng) {
                    Bombing::AllFood(megatons) => {
                        self.console.line(&t!("covert-bombed-all"));
                        self.notify(target_slot, NoticeKind::FoodBombed { megatons });
                    }
                    Bombing::HalfFood(megatons) => {
                        self.console.line(&t!("covert-bombed-some"));
                        self.notify(target_slot, NoticeKind::FoodBombed { megatons });
                    }
                    Bombing::Caught { blew_up } => {
                        self.console.line(&if blew_up {
                            t!("covert-blew-up")
                        } else {
                            t!("covert-electrocuted")
                        });
                        self.notify(target_slot, caught(op, None));
                    }
                }
            }
            Operation::Infiltration if intercept => {
                let (mine, theirs) = pair_mut(&mut self.empires, me, target);
                if covert::intercept(mine, theirs, &mut self.rng) {
                    self.console.line(&t!("covert-spy-planted"));
                } else {
                    self.console.line(&t!("covert-executed"));
                    self.notify(target_slot, NoticeKind::InterceptCaught { by: my_slot });
                }
            }
            Operation::Infiltration => {
                let (mine, theirs) = pair_mut(&mut self.empires, me, target);
                if covert::diplomatic_status(mine, theirs, &mut self.rng) {
                    self.console.line(&t!("covert-spy-success"));
                    self.show_relations(target);
                } else {
                    self.console.line(&t!("covert-executed"));
                    self.notify(target_slot, caught(op, None));
                }
            }
            Operation::Bribe => match covert::bribe(&mut self.empires, me, target, &mut self.rng) {
                Bribe::AlreadyThere => self.console.line(&t!("covert-bribe-already")),
                Bribe::NoAgents => self.console.line(&t!("covert-bribe-no-agents")),
                Bribe::Bribed => self
                    .console
                    .line(&t!("covert-bribed", empire = target_name)),
                Bribe::Caught => {
                    self.console.line(&t!("covert-agent-executed"));
                    self.notify(target_slot, NoticeKind::BribeCaught { by: my_slot });
                }
            },
            Operation::SetUp
            | Operation::Dissension
            | Operation::Demoralize
            | Operation::Hostages => {
                let mission =
                    covert::send(&mut self.empires, me, target, op, framed, &mut self.rng);
                self.missions.push(mission);
                self.console.line(&match op {
                    Operation::SetUp => {
                        let framed_name = self.empire_name(framed.unwrap_or(target_slot));
                        t!(
                            "covert-sent-set-up",
                            empire = target_name,
                            framed = framed_name
                        )
                    }
                    Operation::Dissension => t!("covert-sent-dissension", empire = target_name),
                    Operation::Demoralize => t!("covert-sent-demoralize", empire = target_name),
                    _ => t!("covert-sent-hostages", empire = target_name),
                });
            }
        }
        self.save_all()
    }

    /// The missions sent against this empire act at the start of its turn
    /// (step 5); their senders are told on their next turn.
    pub(crate) fn missions_arrive(&mut self) -> Result<()> {
        let me = self.index();
        let my_slot = self.empires[me].number;
        let (mine, others): (Vec<Mission>, Vec<Mission>) =
            self.missions.drain(..).partition(|m| m.target == my_slot);
        self.missions = others;
        for mission in mine {
            let outcome = covert::resolve(&mut self.empires, &mission, &mut self.rng);
            let amount = match outcome {
                Outcome::Dissension(soldiers) => {
                    self.console
                        .line(&t!("mission-dissension", soldiers = soldiers));
                    soldiers
                }
                Outcome::Demoralized(points) => {
                    self.console.line(&t!("mission-demoralized"));
                    points.into()
                }
                Outcome::Ransom(credits) => {
                    self.console.line(&t!("mission-ransom", credits = credits));
                    credits
                }
                Outcome::SetUp => {
                    let framed = self.empire_name(mission.framed.unwrap_or(mission.sender));
                    self.console.line(&t!("mission-set-up", empire = framed));
                    0
                }
                Outcome::Failed => {
                    self.show_caught(mission.sender, mission.operation, mission.framed);
                    if news::FAILED_COVERT_OPS {
                        // `4c47:0995`, `1034`, `1907`, `2587`.
                        let by = self.plain_name(mission.sender);
                        let target = self.plain_name(my_slot);
                        self.news(match mission.operation {
                            Operation::Dissension => NewsKind::CaughtDissension { by, target },
                            Operation::Demoralize => NewsKind::CaughtDemoralize { by, target },
                            Operation::Hostages => NewsKind::CaughtHostages { by, target },
                            _ => NewsKind::CaughtSetUp {
                                by,
                                framed: self.plain_name(mission.framed.unwrap_or(my_slot)),
                                target,
                            },
                        });
                    }
                    0
                }
            };
            self.notify(
                mission.sender,
                NoticeKind::MissionResult {
                    target: my_slot,
                    operation: mission.operation,
                    framed: mission.framed,
                    success: outcome != Outcome::Failed,
                    amount,
                },
            );
        }
        Ok(())
    }

    /// "A covert agent from X was caught ..." for each operation.
    fn show_caught(&mut self, by: usize, op: Operation, framed: Option<usize>) {
        let who = self.empire_name(by);
        self.console.line(&match op {
            Operation::Spy => t!("caught-spying", empire = who),
            Operation::InsurgentAid => t!("caught-insurgents", empire = who),
            Operation::Bombing => t!("caught-bombing", empire = who),
            Operation::Infiltration => t!("caught-relations", empire = who),
            Operation::Dissension => t!("caught-dissension", empire = who),
            Operation::Demoralize => t!("caught-demoralize", empire = who),
            Operation::Hostages => t!("caught-hostages", empire = who),
            Operation::SetUp => {
                let framed = self.empire_name(framed.unwrap_or(by));
                t!("caught-set-up", empire = who, framed = framed)
            }
            Operation::Bribe => t!("caught-spying", empire = who),
        });
    }

    /// Turn step 17 (`432e:006f`): the empire's double agents, and the
    /// "ALERT!  Double Agents" menu 1 time in 3 when it has some. Every
    /// choice but a refused one ends it.
    pub(crate) fn double_agents(&mut self) -> Result<()> {
        let me = self.index();
        let holders = covert::double_agents(&mut self.empires, me, &mut self.rng);
        if holders.is_empty() || !covert::double_agent_alert(&mut self.rng) {
            return Ok(());
        }
        loop {
            let prices = covert::double_agent_prices(&self.empires[me]);
            let money = self.empires[me].money;
            self.console.newline();
            self.console.title(&t!("double-title"));
            self.console.line(&t!("double-alert"));
            self.console.line(&t!("double-money", credits = money));
            for (i, label) in [
                t!("double-find"),
                t!("double-eliminate"),
                t!("double-bribe"),
            ]
            .into_iter()
            .enumerate()
            {
                let key = char::from(b'1' + i as u8);
                let label = t!("double-entry", label = label, credits = prices[i]);
                self.console.line(&menu_entry(key, &label));
            }
            self.console.line(&menu_entry('Q', &t!("double-ignore")));
            let key = self.console.ask_choice(&t!("covert-which"), "123Q", b'Q')?;
            if key == b'Q' {
                return Ok(());
            }
            let price = prices[usize::from(key - b'1')];
            if price > money {
                self.console.line(&t!("double-cannot-afford"));
                continue;
            }
            if key == b'2' && !self.console.ask_yes_no(&t!("double-sure"), false)? {
                continue;
            }
            self.empires[me].money = sre_core::money::debit(money, price);
            match key {
                b'1' => {
                    let found = covert::find_double_agents(&mut self.empires, me, &mut self.rng);
                    for &slot in &found {
                        let who = self.empire_name(slot);
                        self.console.line(&t!("double-found", empire = who));
                    }
                    self.console
                        .line(&t!("double-found-total", count = found.len()));
                }
                b'2' => {
                    let killed = covert::eliminate_all_spies(&mut self.empires, me);
                    self.console.line(&t!("double-killed", count = killed));
                }
                _ => {
                    if let Some(slot) =
                        covert::bribe_double_agent(&mut self.empires, me, &mut self.rng)
                    {
                        let who = self.empire_name(slot);
                        self.console.line(&t!("double-hired", empire = who));
                    }
                }
            }
            return self.save_all();
        }
    }

    /// The covert notices of an empire's next turn.
    pub(crate) fn show_covert_notice(&mut self, kind: &NoticeKind) {
        match *kind {
            NoticeKind::CovertCaught {
                by,
                operation,
                framed,
            } => self.show_caught(by, operation, framed),
            NoticeKind::FoodBombed { .. } => self.console.line(&t!("bombed-food")),
            NoticeKind::BribeCaught { by } => {
                let who = self.empire_name(by);
                self.console.line(&t!("caught-bribe", empire = who));
            }
            NoticeKind::InterceptCaught { by } => {
                let who = self.empire_name(by);
                self.console.line(&t!("caught-intercept", empire = who));
            }
            NoticeKind::MissionResult {
                target,
                operation,
                framed,
                success,
                amount,
            } => {
                let who = self.empire_name(target);
                self.console.line(&match (operation, success) {
                    (Operation::Dissension, true) => {
                        t!("result-dissension", soldiers = amount, empire = who)
                    }
                    (Operation::Dissension, false) => t!("result-dissension-failed", empire = who),
                    (Operation::Demoralize, true) => t!("result-demoralize", empire = who),
                    (Operation::Demoralize, false) => t!("result-demoralize-failed", empire = who),
                    (Operation::Hostages, true) => {
                        t!("result-hostages", credits = amount, empire = who)
                    }
                    (Operation::Hostages, false) => t!("result-hostages-failed", empire = who),
                    (_, true) => {
                        let framed = self.empire_name(framed.unwrap_or(target));
                        t!("result-set-up", empire = who, framed = framed)
                    }
                    (_, false) => t!("result-set-up-failed", empire = who),
                });
            }
            _ => {}
        }
    }
}
