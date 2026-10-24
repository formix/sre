//! The news on screen (`docs/game/news.md`): Galaxy Menu 2, "New News"
//! (`62b0:0964`), and 3, "Daily News" (`62b0:0a82`).

use sre_core::maintenance::RateChange;
use sre_core::news::{self, InvasionVerb, News, NewsKind, Paper};
use sre_ui::i18n::name;
use sre_ui::{Term, t};

use crate::error::Result;
use crate::pirates::team_name;
use crate::session::Session;
use crate::system::clock_date;

/// An item's lines; a masthead takes two.
fn news_text(item: &News) -> Vec<String> {
    let n = |s: &String| name(s);
    let line = match &item.kind {
        NewsKind::Masthead(paper) => {
            let date = clock_date(item.time);
            return match paper {
                Paper::GalacticStar => {
                    vec![t!("news-star-title", date = date), t!("news-star-rule")]
                }
                Paper::FarmerBob => vec![t!("news-bob-title"), t!("news-bob-rule")],
                Paper::Rahad => vec![t!("news-rahad-title", date = date), t!("news-rahad-rule")],
            };
        }
        NewsKind::Crops(0) => t!("news-crops-0"),
        NewsKind::Crops(1) => t!("news-crops-1"),
        NewsKind::Crops(_) => t!("news-crops-2"),
        NewsKind::Farm(0) => t!("news-farm-0"),
        NewsKind::Farm(2) => t!("news-farm-2"),
        NewsKind::Farm(_) => t!("news-farm-3"),
        NewsKind::Tollway(number) => t!("news-tollway", number = number.to_string()),
        NewsKind::RahadReturns => t!("news-rahad-returns"),
        NewsKind::Military(0) => t!("news-military-0"),
        NewsKind::Military(_) => t!("news-military-2"),
        NewsKind::ScienceStation { number, letter } => {
            t!(
                "news-science-station",
                station = format!("{number}{letter}")
            )
        }
        NewsKind::MilitaryTarget(e) => t!("news-military-target", empire = n(e)),
        NewsKind::StrongOpponent(e) => t!("news-strong-opponent", empire = n(e)),
        NewsKind::UnitedOffense(e) => t!("news-united-offense", empire = n(e)),
        NewsKind::AllQuiet => t!("news-all-quiet"),
        NewsKind::RahadRetiring => t!("news-rahad-retiring"),
        NewsKind::Reko(0) => t!("news-reko-0"),
        NewsKind::Reko(1) => t!("news-reko-1"),
        NewsKind::Reko(_) => t!("news-reko-2"),
        NewsKind::Perot => t!("news-perot"),
        NewsKind::Galaxy(0) => t!("news-galaxy-0"),
        NewsKind::Galaxy(1) => t!("news-galaxy-1"),
        NewsKind::Galaxy(2) => t!("news-galaxy-2"),
        NewsKind::Galaxy(_) => t!("news-galaxy-3"),
        NewsKind::StarBankrupt => t!("news-star-bankrupt"),
        NewsKind::SolarMaster {
            empire,
            again,
            bonus,
        } => {
            if *again {
                t!(
                    "masters-solar-again",
                    empire = n(empire),
                    credits = bonus.to_owned()
                )
            } else {
                t!(
                    "masters-solar",
                    empire = n(empire),
                    credits = bonus.to_owned()
                )
            }
        }
        NewsKind::PlanetMaster { empire, again } => {
            if *again {
                t!("masters-planet-again", empire = n(empire))
            } else {
                t!("masters-planet", empire = n(empire))
            }
        }
        NewsKind::WeaponsMaster { empire, pacts_lost } => {
            if *pacts_lost {
                t!("masters-weapons-pacts", empire = n(empire))
            } else {
                t!("masters-weapons", empire = n(empire))
            }
        }
        NewsKind::Interest { change, rate } => match change {
            RateChange::Boom => t!("interest-boom", rate = rate.to_owned()),
            RateChange::Raids => t!("interest-raids", rate = rate.to_owned()),
            RateChange::Weakening => t!("interest-weakening", rate = rate.to_owned()),
            RateChange::Slightly => t!("interest-slightly", rate = rate.to_owned()),
            RateChange::Rise => t!("interest-rise", rate = rate.to_owned()),
        },
        NewsKind::Collapsed(e) => t!("maintenance-collapsed", empire = n(e)),
        NewsKind::Erased { empire, days } => {
            t!(
                "maintenance-erased",
                empire = n(empire),
                days = days.to_owned()
            )
        }
        NewsKind::Invasion {
            attacker,
            victim,
            verb,
        } => {
            let (a, v) = (n(attacker), n(victim));
            match verb {
                InvasionVerb::Pulverized => t!("news-pulverized", attacker = a, victim = v),
                InvasionVerb::Devastated => t!("news-devastated", attacker = a, victim = v),
                InvasionVerb::Demolished => t!("news-demolished", attacker = a, victim = v),
                InvasionVerb::Invaded => t!("news-invaded", attacker = a, victim = v),
                InvasionVerb::Defeated => t!("news-defeated", attacker = a, victim = v),
                InvasionVerb::CompletelyDestroyed => {
                    t!("news-completely-destroyed", attacker = a, victim = v)
                }
                InvasionVerb::UnsuccessfullyAttacked => {
                    t!("news-unsuccessfully-attacked", attacker = a, victim = v)
                }
            }
        }
        NewsKind::Ambush { attacker, victim } => {
            t!("news-ambush", attacker = n(attacker), victim = n(victim))
        }
        NewsKind::OwnNuke(e) => t!("news-own-nuke", empire = n(e)),
        NewsKind::Nuked { victim, attacker } => {
            t!("news-nuked", victim = n(victim), attacker = n(attacker))
        }
        NewsKind::OwnGas { empire, millions } => {
            t!(
                "news-own-gas",
                empire = n(empire),
                millions = millions.to_owned()
            )
        }
        NewsKind::Gassed { attacker, victim } => {
            t!("news-gassed", attacker = n(attacker), victim = n(victim))
        }
        NewsKind::Psionic { victim, attacker } => {
            t!("news-psionic", victim = n(victim), attacker = n(attacker))
        }
        NewsKind::Raid {
            empire,
            pirate,
            won,
        } => {
            let team = team_name(*pirate);
            if *won {
                t!("news-raided", empire = n(empire), pirate = team)
            } else {
                t!("news-raid-failed", empire = n(empire), pirate = team)
            }
        }
        NewsKind::CaughtInsurgents { by, target } => {
            t!("news-caught-insurgents", by = n(by), target = n(target))
        }
        NewsKind::CaughtDissension { by, target } => {
            t!("news-caught-dissension", by = n(by), target = n(target))
        }
        NewsKind::CaughtDemoralize { by, target } => {
            t!("news-caught-demoralize", by = n(by), target = n(target))
        }
        NewsKind::CaughtHostages { by, target } => {
            t!("news-caught-hostages", by = n(by), target = n(target))
        }
        NewsKind::CaughtSetUp { by, framed, target } => t!(
            "news-caught-set-up",
            by = n(by),
            framed = n(framed),
            target = n(target)
        ),
        NewsKind::CivilWar(e) => t!("news-civil-war", empire = n(e)),
        NewsKind::GameReset => t!("news-game-reset"),
    };
    // RE-CHECK(display): the original sets each item off with a bullet and
    // a colored rule (`5b69:0929`); the remake uses the bullet only
    vec![format!("{}{line}", t!("news-bullet"))]
}

impl<T: Term> Session<'_, T> {
    fn show_news(&mut self, items: &[&News]) {
        for item in items {
            for line in news_text(item) {
                self.console.line(&line);
            }
        }
    }

    /// "New News": everything since the empire last read it.
    pub(crate) fn new_news(&mut self) -> Result<()> {
        let me = self.index();
        let since = self.empires[me].last_news.max(self.galaxy.started);
        self.console.newline();
        self.console
            .line(&t!("news-new-since", date = clock_date(since)));
        let items: Vec<News> = news::new_since(&self.news, &mut self.empires[me], self.now)
            .into_iter()
            .cloned()
            .collect();
        let items: Vec<&News> = items.iter().collect();
        self.show_news(&items);
        self.save()
    }

    /// "Daily News": a day's news, today or 1..9 days ago, until Enter.
    pub(crate) fn daily_news_menu(&mut self) -> Result<()> {
        loop {
            self.console.newline();
            let key = self
                .console
                .ask_choice(&t!("news-which-day"), "0123456789Q", b'Q')?;
            if key == b'Q' {
                return Ok(());
            }
            let days = i64::from(key - b'0');
            self.console.line(&t!("news-days", days = days));
            match news::day(&self.news, &self.galaxy, days) {
                Some(items) => {
                    let items: Vec<News> = items.into_iter().cloned().collect();
                    let items: Vec<&News> = items.iter().collect();
                    self.show_news(&items);
                }
                None => self.console.line(&t!("news-missing", days = days)),
            }
        }
    }
}
