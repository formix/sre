//! The attack menu, turn step 20 (`508f:0121`; `docs/game/attacks.md`),
//! and the reports an attacked empire reads on its next turn.

use sre_core::attack::{self, Forces, Refusal};
use sre_core::empire::weapon;
use sre_core::news::{InvasionVerb, NewsKind};
use sre_core::notice::{Notice, NoticeKind};
use sre_core::pair_mut;
use sre_ui::format::{color, number};
use sre_ui::i18n::name;
use sre_ui::{Term, t};

use crate::diplomacy::kind_name;
use crate::error::Result;
use crate::screens::join;
use crate::session::Session;

pub(crate) fn menu_entry(key: char, label: &str) -> String {
    format!(
        "{}[{key}] {}{label}{}",
        color::MENU_KEY,
        color::MENU_ITEM,
        color::NORMAL
    )
}

/// "300 soldiers, 12 fighters and 2 generals", or "nothing".
pub(crate) fn losses(items: &[(i32, String)]) -> String {
    let list: Vec<String> = items
        .iter()
        .filter(|(n, _)| *n > 0)
        .map(|(n, label)| format!("{} {label}", number((*n).into())))
        .collect();
    if list.is_empty() {
        t!("trade-nothing")
    } else {
        join(&list)
    }
}

fn army(f: &Forces) -> Vec<(i32, String)> {
    vec![
        (f.soldiers, t!("unit-soldier", count = f.soldiers)),
        (f.fighters, t!("unit-fighter", count = f.fighters)),
        (
            f.heavy_cruisers,
            t!("unit-heavy-cruiser", count = f.heavy_cruisers),
        ),
        (
            f.light_cruisers,
            t!("unit-light-cruiser", count = f.light_cruisers),
        ),
    ]
}

/// The defender's losses: soldiers, defense stations (in `fighters`) and
/// cruisers.
fn defenses(f: &Forces) -> Vec<(i32, String)> {
    vec![
        (f.soldiers, t!("unit-soldier", count = f.soldiers)),
        (f.fighters, t!("unit-defense-station", count = f.fighters)),
        (
            f.heavy_cruisers,
            t!("unit-heavy-cruiser", count = f.heavy_cruisers),
        ),
        (
            f.light_cruisers,
            t!("unit-light-cruiser", count = f.light_cruisers),
        ),
    ]
}

/// The defender's report of an invasion, by the battle's score
/// (`3f61:00cb`).
fn invaded_line(attacker: &str, score: i32) -> String {
    let attacker = attacker.to_string();
    match score {
        11.. => t!("invaded-demolished", empire = attacker),
        5..=10 => t!("invaded-devastation", empire = attacker),
        3..=4 => t!("invaded-damage", empire = attacker),
        1..=2 => t!("invaded-defeated", empire = attacker),
        -2..=0 => t!("invaded-repelled", empire = attacker),
        -5..=-3 => t!("invaded-unable", empire = attacker),
        _ => t!("invaded-feeble", empire = attacker),
    }
}

impl<T: Term> Session<'_, T> {
    /// "Attack Options" (`508f:0121`), from the end-of-turn menu, until the
    /// player quits; `preselect` is a choice typed there (1..7). Returns
    /// whether an attack took place (no other one this turn then).
    pub(crate) fn attack_menu(&mut self, mut preselect: Option<u8>) -> Result<bool> {
        self.attack_made = false;
        loop {
            let choice = match preselect.take() {
                Some(choice) => choice,
                None => self.attack_choice()?,
            };
            let bomb = match choice {
                b'Q' => return Ok(self.attack_made),
                // A raid or a spy report ends the menu (`508f:0450..04b5`).
                b'3' => {
                    if self.pirate_raid()? {
                        return Ok(true);
                    }
                    continue;
                }
                b'4' => {
                    self.spy_on_pirates();
                    return Ok(true);
                }
                b'5' => Some((weapon::NUCLEAR_BOMB, t!("attack-no-nuclear"))),
                b'6' => Some((weapon::CHEMICALS, t!("attack-no-chemical"))),
                b'7' => Some((weapon::PSIONIC_BOMB, t!("attack-no-psionic"))),
                _ => None,
            };
            if let Some((bit, missing)) = bomb
                && self.empire().weapons & bit == 0
            {
                self.console.line(&missing);
                continue;
            }
            self.console.newline();
            let Some(target) = self.choose_empire(&t!("attack-whom"))? else {
                continue;
            };
            if !self.permission(target)? {
                continue;
            }
            // RE-CHECK(flow): the remake goes back to the menu after an
            // attack. The original leaves it when a local is non-zero
            // (`[bp-0x14]`, not traced: perhaps "an attack took place", so
            // one attack per turn) [orig 508f:08b4]
            match choice {
                b'1' => self.invasion(target)?,
                b'2' => self.guerilla(target)?,
                b'5' => self.nuclear(target)?,
                b'6' => self.chemical(target)?,
                _ => self.psionic(target)?,
            }
        }
    }

    /// The menu itself (`508f:0121`).
    fn attack_choice(&mut self) -> Result<u8> {
        self.console.newline();
        self.console.title(&t!("attack-title"));
        for (key, label) in [
            ('1', t!("attack-conventional")),
            ('2', t!("attack-guerilla")),
            ('3', t!("attack-pirate-raid")),
            ('4', t!("attack-pirate-spy")),
            ('5', t!("attack-nuclear")),
            ('6', t!("attack-chemical")),
            ('7', t!("attack-psionic")),
            ('Q', t!("attack-quit")),
        ] {
            self.console.line(&menu_entry(key, &label));
        }
        Ok(self
            .console
            .ask_choice(&t!("attack-which"), "1234567Q", b'Q')?)
    }

    /// The permission check (`5c5b:0000`, `508f:0000`), with its questions.
    fn permission(&mut self, target_slot: usize) -> Result<bool> {
        let me = self.index();
        let target = self.position_of(target_slot);
        let target_name = name(&self.empires[target].name);
        let permission = match attack::may_attack(&self.empires[me], &self.empires[target]) {
            Ok(permission) => permission,
            Err(refusal) => {
                if let Refusal::Neutrality | Refusal::Allied = refusal {
                    let treaty = self.empires[target].treaties[self.empires[me].number];
                    self.console.line(&t!(
                        "attack-have-treaty",
                        treaty = kind_name(treaty.kind),
                        empire = target_name.clone()
                    ));
                }
                self.console.line(&match refusal {
                    Refusal::Protected => t!("attack-protected", empire = target_name),
                    Refusal::Neutrality => t!("attack-neutrality"),
                    Refusal::Allied => t!("attack-allied"),
                    Refusal::Collapsed => t!("attack-collapsed"),
                    Refusal::NeedDefense => t!("attack-need-defense"),
                    Refusal::NeedSoldiers => t!("attack-need-soldiers"),
                    Refusal::TooSmall => t!("attack-too-small"),
                });
                return Ok(false);
            }
        };
        if let Some(treaty) = permission.treaty {
            self.console.line(&t!(
                "attack-have-treaty",
                treaty = kind_name(treaty.kind),
                empire = target_name
            ));
        }
        if permission.ask_continue && !self.console.ask_yes_no(&t!("attack-continue"), false)? {
            return Ok(false);
        }
        if permission.void_protection
            && !self
                .console
                .ask_yes_no(&t!("attack-void-protection"), false)?
        {
            return Ok(false);
        }
        Ok(true)
    }

    fn position_of(&self, slot: usize) -> usize {
        self.empires
            .iter()
            .position(|e| e.number == slot)
            .expect("an empire of the galaxy")
    }

    fn tell(&mut self, recipient: usize, kind: NoticeKind) {
        self.notices.push(Notice {
            recipient,
            time: self.now,
            kind,
        });
    }

    /// Begins the attack: protection given up, the treaty ended.
    fn begin(&mut self, target: usize) {
        self.attack_made = true;
        let me = self.index();
        let (mine, theirs) = pair_mut(&mut self.empires, me, target);
        attack::begin(mine, theirs);
    }

    /// The conventional invasion (`3b7a:0325`).
    fn invasion(&mut self, target_slot: usize) -> Result<()> {
        let me = self.index();
        let target = self.position_of(target_slot);
        let (max, short_generals, short_carriers) = attack::max_forces(&self.empires[me]);
        if short_generals || short_carriers {
            self.console.line(&match (short_generals, short_carriers) {
                (true, true) => t!("attack-short-both"),
                (true, false) => t!("attack-short-generals"),
                _ => t!("attack-short-carriers"),
            });
        }
        let ask = |console: &mut sre_ui::Console<T>, prompt: String, max: i32| {
            console.ask_amount(&prompt, 0, max.into()).map(|n| n as i32)
        };
        let sent = Forces {
            soldiers: ask(
                &mut self.console,
                t!("attack-take-soldiers", max = max.soldiers),
                max.soldiers,
            )?,
            fighters: ask(
                &mut self.console,
                t!("attack-take-fighters", max = max.fighters),
                max.fighters,
            )?,
            light_cruisers: ask(
                &mut self.console,
                t!("attack-take-light-cruisers", max = max.light_cruisers),
                max.light_cruisers,
            )?,
            heavy_cruisers: ask(
                &mut self.console,
                t!("attack-take-heavy-cruisers", max = max.heavy_cruisers),
                max.heavy_cruisers,
            )?,
        };
        if sent == Forces::default() {
            self.console.line(&t!("attack-aborted"));
            return Ok(());
        }
        self.begin(target);
        let me_slot = self.empires[me].number;
        let report = attack::invade(&mut self.empires, me, target, sent, &mut self.rng);
        let defender = name(&self.empires[target].name);
        self.console.newline();
        if report.drafted > 0 {
            self.console
                .line(&t!("attack-drafted", soldiers = report.drafted));
        }
        let (ally_soldiers, ally_cruisers) = report
            .allies
            .iter()
            .fold((0, 0), |(s, c), a| (s + a.soldiers, c + a.heavy_cruisers));
        if !report.allies.is_empty() {
            self.console.line(&t!(
                "attack-allies-send",
                empire = defender.clone(),
                soldiers = ally_soldiers,
                cruisers = ally_cruisers
            ));
        }
        if report.won() {
            self.console.line(&t!("attack-won"));
            self.console.line(&t!(
                "attack-captured",
                planets = report.planets_taken(),
                credits = report.credits
            ));
            if report.wiped_out {
                self.console
                    .line(&t!("attack-wiped-out", empire = defender.clone()));
            }
        } else {
            self.console.line(&t!("attack-lost"));
        }
        let mut lost = army(&report.attacker_lost);
        lost.push((
            report.generals_lost,
            t!("unit-general", count = report.generals_lost),
        ));
        lost.push((
            report.carriers_lost,
            t!("unit-carrier", count = report.carriers_lost),
        ));
        self.console
            .line(&t!("attack-you-lost", units = losses(&lost)));
        self.console.line(&t!(
            "attack-they-lost",
            empire = defender,
            units = losses(&defenses(&report.defender_lost))
        ));

        // The news (`3f61:0209`).
        let victim = &self.empires[target];
        let destroyed = victim.planets.total() == 0 || victim.population == 0;
        let (attacker, victim) = (self.empires[me].name.clone(), victim.name.clone());
        self.news(NewsKind::Invasion {
            attacker,
            victim,
            verb: InvasionVerb::from_score(report.score, destroyed),
        });
        let d = report.defender_lost;
        self.tell(
            target_slot,
            NoticeKind::Invaded {
                by: me_slot,
                score: report.score,
                planets: report.planets_taken(),
                credits: report.credits,
                soldiers: d.soldiers,
                defense_stations: d.fighters,
                heavy_cruisers: d.heavy_cruisers,
                light_cruisers: d.light_cruisers,
            },
        );
        for help in &report.allies {
            self.tell(
                help.ally,
                NoticeKind::AllyDefended {
                    ally: target_slot,
                    attacker: me_slot,
                    soldiers: help.soldiers_lost,
                    heavy_cruisers: help.heavy_cruisers_lost,
                },
            );
        }
        self.save_all()
    }

    /// The guerilla ambush (`545d:0000`).
    fn guerilla(&mut self, target_slot: usize) -> Result<()> {
        let me = self.index();
        let target = self.position_of(target_slot);
        let soldiers = self.empires[me].soldiers;
        self.console
            .line(&t!("guerilla-you-have", soldiers = soldiers));
        let sent =
            self.console
                .ask_amount(&t!("guerilla-send", max = soldiers), 0, soldiers.into())?
                as i32;
        if sent == 0 {
            self.console.line(&t!("attack-aborted"));
            return Ok(());
        }
        let withdraw = self.console.ask_amount(
            &t!("guerilla-withdraw", max = sent),
            (sent / 2).into(),
            sent.into(),
        )? as i32;
        self.begin(target);
        self.console.line(&t!("guerilla-battle"));
        let me_slot = self.empires[me].number;
        let (mine, theirs) = pair_mut(&mut self.empires, me, target);
        let report = attack::ambush(mine, theirs, sent, withdraw, &mut self.rng);
        let defender = name(&self.empires[target].name);
        if report.result > 0 {
            self.console.line(&t!("guerilla-success"));
            if report.riots {
                self.console.line(&t!("guerilla-riots"));
            }
        } else {
            self.console
                .line(&t!("guerilla-discovered", empire = defender));
            let attacker = self.empires[me].name.clone();
            let victim = self.empires[target].name.clone();
            self.news(NewsKind::Ambush { attacker, victim });
        }
        self.console
            .line(&t!("guerilla-you-lost", soldiers = report.attacker_lost));
        self.tell(
            target_slot,
            NoticeKind::Ambushed {
                by: (report.result <= 0).then_some(me_slot),
                soldiers: report.defender_lost,
            },
        );
        self.save_all()
    }

    /// The nuclear offensive (`5c5b:060b`).
    fn nuclear(&mut self, target_slot: usize) -> Result<()> {
        if !self.console.ask_yes_no(&t!("nuclear-warning"), false)? {
            return Ok(());
        }
        let me = self.index();
        let target = self.position_of(target_slot);
        self.begin(target);
        let me_slot = self.empires[me].number;
        let (mine, theirs) = pair_mut(&mut self.empires, me, target);
        let report = attack::nuke(mine, theirs, &mut self.galaxy, &mut self.rng);
        let (attacker, victim) = (
            self.empires[me].name.clone(),
            self.empires[target].name.clone(),
        );
        if report.booby_trapped {
            self.console
                .line(&t!("nuclear-booby-trapped", planets = report.planets));
            self.news(NewsKind::OwnNuke(attacker));
        } else {
            self.news(NewsKind::Nuked { victim, attacker });
            self.console
                .line(&t!("nuclear-destroyed", planets = report.planets));
            self.tell(
                target_slot,
                NoticeKind::Nuked {
                    by: me_slot,
                    planets: report.planets,
                },
            );
        }
        self.save_all()
    }

    /// Chemical warfare (`5c5b:0f19`).
    fn chemical(&mut self, target_slot: usize) -> Result<()> {
        if !self.console.ask_yes_no(&t!("chemical-warning"), false)? {
            return Ok(());
        }
        let me = self.index();
        let target = self.position_of(target_slot);
        self.begin(target);
        let me_slot = self.empires[me].number;
        let agents = self.empires[target].agents;
        let (mine, theirs) = pair_mut(&mut self.empires, me, target);
        let report = attack::chemicals(mine, theirs, &mut self.rng);
        self.console.line(&if report.sabotaged {
            t!(
                "chemical-sabotaged",
                agents = agents,
                millions = report.killed
            )
        } else {
            t!("chemical-killed", millions = report.killed)
        });
        let (attacker, victim) = (
            self.empires[me].name.clone(),
            self.empires[target].name.clone(),
        );
        self.news(if report.sabotaged {
            NewsKind::OwnGas {
                empire: attacker,
                millions: report.killed,
            }
        } else {
            NewsKind::Gassed { attacker, victim }
        });
        self.tell(
            target_slot,
            NoticeKind::Gassed {
                by: me_slot,
                killed: report.killed,
                sabotaged: report.sabotaged,
            },
        );
        self.save_all()
    }

    /// The psionic attack (`5c5b:1862`).
    fn psionic(&mut self, target_slot: usize) -> Result<()> {
        if !self.console.ask_yes_no(&t!("psionic-sure"), false)? {
            return Ok(());
        }
        let me = self.index();
        let target = self.position_of(target_slot);
        self.begin(target);
        let me_slot = self.empires[me].number;
        let (mine, theirs) = pair_mut(&mut self.empires, me, target);
        attack::psionic(mine, theirs);
        let defender = name(&self.empires[target].name);
        self.console.line(&t!("psionic-done", empire = defender));
        let (attacker, victim) = (
            self.empires[me].name.clone(),
            self.empires[target].name.clone(),
        );
        self.news(NewsKind::Psionic { victim, attacker });
        self.tell(target_slot, NoticeKind::Psionic { by: me_slot });
        self.save_all()
    }

    /// The reports of the attacks against this empire since its last turn.
    pub(crate) fn show_attack_notice(&mut self, kind: &NoticeKind) {
        let line = match *kind {
            NoticeKind::Invaded {
                by,
                score,
                planets,
                credits,
                soldiers,
                defense_stations,
                heavy_cruisers,
                light_cruisers,
            } => {
                let attacker = self.empire_name(by);
                self.console.line(&invaded_line(&attacker, score));
                if planets > 0 || credits > 0 {
                    self.console
                        .line(&t!("invaded-taken", planets = planets, credits = credits));
                }
                let lost = defenses(&Forces {
                    soldiers,
                    fighters: defense_stations,
                    heavy_cruisers,
                    light_cruisers,
                });
                t!("invaded-losses", units = losses(&lost))
            }
            NoticeKind::AllyDefended {
                ally,
                attacker,
                soldiers,
                heavy_cruisers,
            } => t!(
                "ally-defended",
                ally = self.empire_name(ally),
                empire = self.empire_name(attacker),
                units = losses(&[
                    (soldiers, t!("unit-soldier", count = soldiers)),
                    (
                        heavy_cruisers,
                        t!("unit-heavy-cruiser", count = heavy_cruisers)
                    ),
                ])
            ),
            NoticeKind::Ambushed { by: None, soldiers } => {
                t!("ambushed-secret", soldiers = soldiers)
            }
            NoticeKind::Ambushed {
                by: Some(by),
                soldiers,
            } => t!(
                "ambushed-by",
                empire = self.empire_name(by),
                soldiers = soldiers
            ),
            NoticeKind::Nuked { by, planets } => {
                t!("nuked-by", empire = self.empire_name(by), planets = planets)
            }
            NoticeKind::Gassed {
                by,
                killed,
                sabotaged,
            } => {
                let attacker = self.empire_name(by);
                if sabotaged {
                    t!("gassed-sabotaged", empire = attacker)
                } else {
                    t!("gassed-by", empire = attacker, millions = killed)
                }
            }
            NoticeKind::Psionic { by } => t!("psionic-by", empire = self.empire_name(by)),
            _ => {
                self.show_covert_notice(kind);
                return;
            }
        };
        self.console.line(&line);
    }
}
