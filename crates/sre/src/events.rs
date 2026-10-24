//! Turn step 9 on screen (`6571:2459`; `docs/game/events.md`): what the
//! pirates, the research planets and the crowds did, and the weapon
//! traders' offers.

use sre_core::events::{self, Event, Leader, Offer};
use sre_ui::{Term, t};

use crate::error::Result;
use crate::pirates::pirate_name;
use crate::session::Session;

fn research_text(index: usize) -> String {
    match index {
        0 => t!("research-0"),
        1 => t!("research-1"),
        2 => t!("research-2"),
        3 => t!("research-3"),
        4 => t!("research-4"),
        5 => t!("research-5"),
        6 => t!("research-6"),
        7 => t!("research-7"),
        8 => t!("research-8"),
        9 => t!("research-9"),
        10 => t!("research-10"),
        11 => t!("research-11"),
        12 => t!("research-12"),
        13 => t!("research-13"),
        14 => t!("research-14"),
        15 => t!("research-15"),
        16 => t!("research-16"),
        17 => t!("research-17"),
        18 => t!("research-18"),
        19 => t!("research-19"),
        20 => t!("research-20"),
        21 => t!("research-21"),
        22 => t!("research-22"),
        23 => t!("research-23"),
        24 => t!("research-24"),
        25 => t!("research-25"),
        26 => t!("research-26"),
        27 => t!("research-27"),
        28 => t!("research-28"),
        29 => t!("research-29"),
        30 => t!("research-30"),
        31 => t!("research-31"),
        32 => t!("research-32"),
        33 => t!("research-33"),
        34 => t!("research-34"),
        35 => t!("research-35"),
        36 => t!("research-36"),
        37 => t!("research-37"),
        38 => t!("research-38"),
        39 => t!("research-39"),
        _ => t!("research-40"),
    }
}

fn leader_text(n: u8) -> String {
    match n {
        0 => t!("event-leader-0"),
        1 => t!("event-leader-1"),
        2 => t!("event-leader-2"),
        3 => t!("event-leader-3"),
        4 => t!("event-leader-4"),
        5 => t!("event-leader-5"),
        _ => t!("event-leader-6"),
    }
}

fn disaster_text(cause: u8) -> String {
    match cause {
        0 => t!("event-disaster-0"),
        1 => t!("event-disaster-1"),
        2 => t!("event-disaster-2"),
        3 => t!("event-disaster-3"),
        4 => t!("event-disaster-4"),
        5 => t!("event-disaster-5"),
        6 => t!("event-disaster-6"),
        7 => t!("event-disaster-7"),
        _ => t!("event-disaster-8"),
    }
}

/// The line of one event; `pirate` is the team's name.
fn event_text(event: &Event, pirate: &str) -> String {
    let pirate = pirate.to_string();
    match *event {
        Event::Revolt { planets, leader } => {
            let leader = match leader {
                Leader::Named(n) => leader_text(n),
                Leader::Sysop => t!("event-leader-sysop"),
                Leader::Pirate => pirate,
            };
            t!("event-revolt", planets = planets, leader = leader)
        }
        Event::CreditsStolen { credits } => {
            t!("event-credits-stolen", credits = credits, pirate = pirate)
        }
        Event::CruisersStolen { cruisers } => {
            t!(
                "event-cruisers-stolen",
                cruisers = cruisers,
                pirate = pirate
            )
        }
        Event::AuntEdna { cruisers } => t!("event-aunt-edna", cruisers = cruisers),
        Event::TaxRiots { millions, violence } => {
            let riots = t!("event-tax-riots", millions = millions);
            if violence {
                format!("{riots}\n{}", t!("event-violence"))
            } else {
                riots
            }
        }
        Event::FoodEaten { megatons, eater } => match eater {
            0 => t!("event-food-eaten-0", megatons = megatons),
            1 => t!("event-food-eaten-1", megatons = megatons),
            2 => t!("event-food-eaten-2", megatons = megatons),
            3 => t!("event-food-eaten-3", megatons = megatons),
            _ => t!("event-food-eaten-4", megatons = megatons),
        },
        Event::FoodStolen { megatons } => {
            t!("event-food-stolen", megatons = megatons, pirate = pirate)
        }
        Event::HarshWeather { megatons } => t!("event-harsh-weather", megatons = megatons),
        Event::Birthday { megatons, food } => {
            let food = match food {
                0 => t!("event-birthday-0"),
                1 => t!("event-birthday-1"),
                2 => t!("event-birthday-2"),
                3 => t!("event-birthday-3"),
                _ => t!("event-birthday-4"),
            };
            t!("event-birthday", megatons = megatons, food = food)
        }
        Event::PumpingAccident { exatons } => t!("event-pumping-accident", exatons = exatons),
        Event::AdvisorBurped { exatons } => t!("event-advisor-burped", exatons = exatons),
        Event::Deserters { soldiers } => t!("event-deserters", soldiers = soldiers),
        Event::Recruits { soldiers } => t!("event-recruits", soldiers = soldiers),
        Event::GeneralCaptured => t!("event-general-captured", pirate = pirate),
        Event::GeneralHanged => t!("event-general-hanged"),
        Event::GeneralBungee => t!("event-general-bungee"),
        Event::AgentsCaptured { agents } => {
            t!("event-agents-captured", agents = agents, pirate = pirate)
        }
        Event::SoldiersForced { soldiers } => {
            t!(
                "event-soldiers-forced",
                soldiers = soldiers,
                pirate = pirate
            )
        }
        Event::Disaster { planets, cause } => {
            let how = match cause {
                Some(cause) => disaster_text(cause),
                None => t!("event-disaster-captured", pirate = pirate),
            };
            t!("event-disaster", planets = planets, how = how)
        }
        Event::Research { index } => research_text(index),
        Event::Mothership => t!("event-mothership"),
        Event::AgentsKilled { agents } => t!("event-agents-killed", agents = agents),
        Event::GeneralsKilled { generals } => {
            t!("event-generals-killed", generals = generals)
        }
    }
}

impl<T: Term> Session<'_, T> {
    /// Step 9, right after production.
    pub(crate) fn events(&mut self) -> Result<()> {
        let me = self.index();
        let report = events::run(
            &mut self.empires[me],
            &self.galaxy,
            &mut self.pirates,
            &mut self.rng,
        );
        let pirate = report
            .pirate
            .map(|i| pirate_name(&self.pirates[i]))
            .unwrap_or_default();
        if !report.events.is_empty() {
            self.console.newline();
        }
        for event in &report.events {
            self.console.line(&event_text(event, &pirate));
        }
        for offer in report.offers {
            self.trader(offer)?;
        }
        Ok(())
    }

    /// A weapon trader's offer (`6571:2940..`).
    fn trader(&mut self, offer: Offer) -> Result<()> {
        let price = offer.price(&self.galaxy);
        let (pitch, question, bought, short) = match offer {
            Offer::Nuclear { trader } => {
                let trader = match trader {
                    0 => t!("trader-0"),
                    1 => t!("trader-1"),
                    2 => t!("trader-2"),
                    3 => t!("trader-3"),
                    _ => t!("trader-4"),
                };
                (
                    t!("trader-nuclear", trader = trader),
                    t!("trader-nuclear-buy"),
                    t!("trader-nuclear-bought"),
                    t!("trader-nuclear-short"),
                )
            }
            Offer::Chemicals => (
                t!("trader-chemicals"),
                t!("trader-chemicals-buy"),
                t!("trader-chemicals-bought"),
                t!("trader-chemicals-short"),
            ),
            Offer::Psionic => (
                t!("trader-psionic"),
                t!("trader-psionic-buy", credits = price),
                t!("trader-psionic-bought"),
                t!("trader-psionic-short"),
            ),
        };
        self.console.newline();
        self.console.line(&pitch);
        let me = self.index();
        if !offer.affordable(&self.empires[me], &self.galaxy) {
            self.console.line(&short);
            return Ok(());
        }
        // RE-CHECK(flow): the questions' defaults are not known; No is
        // taken [orig 43df:0b60]
        if !self.console.ask_yes_no(&question, false)? {
            return Ok(());
        }
        let from_bank = offer.bank_can_pay(&self.empires[me], &self.galaxy)
            && self.console.ask_yes_no(&t!("trader-withdraw"), false)?;
        offer.buy(&mut self.empires[me], &mut self.galaxy, from_bank);
        self.console.line(&bought);
        Ok(())
    }
}
