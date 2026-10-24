//! Turn step 9 (`6571:2459`, `docs/game/events.md`): the random events of
//! a pirate team, research, the mothership, the overpopulation of agents
//! and generals, and the weapon traders' offers.
//!
//! Random events need not match the original draw for draw (issue #4):
//! their triggers and sizes are the original's, and the screens the
//! original shows with some of them are left out.

use crate::empire::{Empire, weapon};
use crate::galaxy::Galaxy;
use crate::money;
use crate::pirate::{self, Pirate};
use crate::planets::PlanetType;
use crate::rng::Rng;

/// One research result (`DATA/RESEARCH.DAT`, 41 records; the message is
/// `research-<index>` in the catalogs).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Research {
    /// Research points per planet of the type.
    pub cost: i32,
    pub planet: PlanetType,
    /// Raises the base production (1) or the current one (2).
    pub raises_base: bool,
    pub amount: i32,
}

const fn research(cost: i32, planet: PlanetType, mode: i32, amount: i32) -> Research {
    Research {
        cost,
        planet,
        raises_base: mode == 1,
        amount,
    }
}

use PlanetType::{AntiPollution, Education, Food, Ore, Supply, Tourism, Urban};

/// `RESEARCH.DAT`, in its order.
pub const RESEARCH: [Research; 41] = [
    research(150, Ore, 1, 20),
    research(100, Ore, 1, 10),
    research(50, Ore, 2, 20),
    research(70, Ore, 2, 100),
    research(70, Tourism, 2, 100),
    research(60, Tourism, 2, 50),
    research(60, Tourism, 2, 40),
    research(60, Tourism, 2, 50),
    research(60, Tourism, 2, 50),
    research(100, Tourism, 1, 10),
    research(100, Tourism, 1, -5),
    research(100, Tourism, 1, 5),
    research(100, Tourism, 1, 15),
    research(50, Education, 2, 5),
    research(50, Education, 2, 30),
    research(50, Education, 2, 15),
    research(50, Education, 2, -3),
    research(50, Education, 2, 20),
    research(50, Education, 2, -15),
    research(50, Education, 2, -20),
    research(100, Food, 2, 15),
    research(60, Food, 2, 3),
    research(80, Food, 2, 10),
    research(180, Food, 1, 1),
    research(500, Supply, 2, 5),
    research(200, Supply, 2, 3),
    research(100, AntiPollution, 1, 1),
    research(100, AntiPollution, 2, 3),
    research(100, Tourism, 1, 10),
    research(100, Tourism, 1, 5),
    research(100, Tourism, 1, 15),
    research(100, Urban, 2, 100),
    research(50, Urban, 2, 20),
    research(50, Urban, 2, 40),
    research(50, Urban, 2, 50),
    research(50, Urban, 2, 40),
    research(50, Urban, 2, 30),
    research(50, Urban, 2, 10),
    research(50, Urban, 2, 20),
    research(50, Urban, 2, 50),
    research(50, Urban, 2, 30),
];

/// Who led a revolt (`6571:0338`): one of seven named leaders, the Sysop,
/// or the pirate team itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Leader {
    /// 0..6: Amit Patel, Emperor Reko, Bill Clinton, Gengher Kahn, King
    /// Jello, a Talking Horse, Ziggy the Dinosaur.
    Named(u8),
    /// The original names its sysop, in a remote session; the remake keeps
    /// the Sysop without a name.
    Sysop,
    Pirate,
}

/// What happened, in the order the original tells it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// Planets revolt and join the pirate team.
    Revolt { planets: i32, leader: Leader },
    /// "N credits were stolen by <pirate>!"
    CreditsStolen { credits: i32 },
    /// "N cruisers were stolen by <pirate>."
    CruisersStolen { cruisers: i32 },
    /// "N cruisers were given to you by Aunt Edna!"
    AuntEdna { cruisers: i32 },
    /// "N million people were killed in riots due to high tax rates!",
    /// and "Violence increases in your empire!" when it did.
    TaxRiots { millions: i32, violence: bool },
    /// Food lost to a creature: 0 velociraptors, 1 crop disease, 2
    /// Arcadian locusts, 3 Amit Patel, 4 the hungry Sysop.
    FoodEaten { megatons: i32, eater: u8 },
    /// "N megatons of food were stolen by <pirate>!"
    FoodStolen { megatons: i32 },
    /// "... destroyed due to harsh weather."
    HarshWeather { megatons: i32 },
    /// A birthday present: 0 potatoes and onions, 1 carrots and peas, 2
    /// leafy vegetables, 3 candy bars, 4 cheese.
    Birthday { megatons: i32, food: u8 },
    /// "... toxic fumes were released due to a pumping accident."
    PumpingAccident { exatons: i32 },
    /// "... released when one of your advisors burped."
    AdvisorBurped { exatons: i32 },
    /// "N soldiers desert your training camps." (to the pirates)
    Deserters { soldiers: i32 },
    /// "N soldiers joined your army."
    Recruits { soldiers: i32 },
    /// "A general was captured by <pirate>."
    GeneralCaptured,
    /// "... lost a game of Solar Hangman, and was hanged."
    GeneralHanged,
    /// "... was lost bungee-jumping off the cliffs of Raekel IV."
    GeneralBungee,
    /// "N covert agents were captured by <pirate>."
    AgentsCaptured { agents: i32 },
    /// "N soldiers have been forced to join the <pirate> force."
    SoldiersForced { soldiers: i32 },
    /// Planets lost (`6571:1d2e`): to one of nine disasters (0..8), or
    /// captured by the pirate team (`None`).
    Disaster { planets: i32, cause: Option<u8> },
    /// A research result, by its index in [`RESEARCH`].
    Research { index: usize },
    /// "Your research planets develop a Mothership carrier ..."
    Mothership,
    /// "N covert agents are killed in covert civil wars caused by spy
    /// overpopulation."
    AgentsKilled { agents: i32 },
    /// "N generals kill each other in military conflicts caused by
    /// overpopulation of generals."
    GeneralsKilled { generals: i32 },
}

/// A weapon trader's offer (`6571:2940..`), answered by the player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Offer {
    /// A Nuclear Bomb, from one of five traders (0..4: a sleazy trader,
    /// Bauk'ar de Gorash, Torras Ysarr, a well dressed trader, Diku Mudd).
    Nuclear { trader: u8 },
    /// A megaton (barrel) of Chemicals.
    Chemicals,
    /// A one-pound Psionic Bomb, at the galaxy's price.
    Psionic,
}

pub const NUCLEAR_PRICE: i32 = 3_000_000;
pub const CHEMICALS_PRICE: i32 = 1_000_000;

impl Offer {
    pub fn price(self, galaxy: &Galaxy) -> i32 {
        match self {
            Offer::Nuclear { .. } => NUCLEAR_PRICE,
            Offer::Chemicals => CHEMICALS_PRICE,
            Offer::Psionic => galaxy.psionic_price,
        }
    }

    fn bit(self) -> u8 {
        match self {
            Offer::Nuclear { .. } => weapon::NUCLEAR_BOMB,
            Offer::Chemicals => weapon::CHEMICALS,
            Offer::Psionic => weapon::PSIONIC_BOMB,
        }
    }

    /// Only money and the bank together pay; otherwise "But you can't
    /// afford it" without a question (`6571:2b4b`).
    pub fn affordable(self, empire: &Empire, galaxy: &Galaxy) -> bool {
        i64::from(empire.money) + i64::from(empire.bank) >= i64::from(self.price(galaxy))
    }

    /// "Withdraw funds from the bank for this purchase" is asked when the
    /// bank alone could pay (`6571:2ba5`).
    pub fn bank_can_pay(self, empire: &Empire, galaxy: &Galaxy) -> bool {
        empire.bank >= self.price(galaxy)
    }

    /// The purchase (`6571:2bea..2ca2`): from the bank when asked to,
    /// otherwise from the money first and the rest from the bank. A sold
    /// psionic bomb makes the next one dearer.
    pub fn buy(self, empire: &mut Empire, galaxy: &mut Galaxy, from_bank: bool) {
        let price = self.price(galaxy);
        empire.weapons |= self.bit();
        if from_bank {
            empire.bank = money::debit(empire.bank, price);
        } else if empire.money >= price {
            empire.money = money::debit(empire.money, price);
        } else {
            empire.bank = money::debit(empire.bank, price - empire.money);
            empire.money = 0;
        }
        if self == Offer::Psionic {
            galaxy.psionic_price = price.saturating_mul(3).saturating_add(1_000_000);
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EventReport {
    /// The pirate team of the random events, by index.
    pub pirate: Option<usize>,
    pub events: Vec<Event>,
    pub offers: Vec<Offer>,
}

/// Step 9 for `empire`, out of the original's order only in that the
/// offers are answered after all the rest.
pub fn run(
    empire: &mut Empire,
    galaxy: &Galaxy,
    pirates: &mut [Pirate],
    rng: &mut Rng,
) -> EventReport {
    let mut report = EventReport::default();
    if !pirates.is_empty() {
        let team = pirate::pick_for(pirates, empire.number, rng);
        report.pirate = Some(team);
        random_events(empire, galaxy, &mut pirates[team], rng, &mut report.events);
    }
    if rng.rnd(3) == 0 {
        research_planets(empire, rng, &mut report.events);
    } else if empire.research >= 10_000 && empire.weapons & weapon::MOTHERSHIP == 0 {
        empire.weapons |= weapon::MOTHERSHIP;
        report.events.push(Event::Mothership);
    }
    overpopulation(empire, &mut report.events);
    report.offers = weapon_traders(empire, rng);
    report
}

fn research_planets(empire: &mut Empire, rng: &mut Rng, events: &mut Vec<Event>) {
    let index = rng.rnd(RESEARCH.len() as i32) as usize;
    let r = RESEARCH[index];
    let count = empire.planets[r.planet].count;
    let cost = count.saturating_mul(r.cost);
    if cost <= empire.research && count > 0 && rng.rnd(2) == 0 {
        let group = &mut empire.planets[r.planet];
        if r.raises_base {
            group.base_production += r.amount;
        } else {
            group.current_production += r.amount;
        }
        empire.research -= cost;
        events.push(Event::Research { index });
    }
}

/// Government planets house 50 generals or 300 agents each (`48cb:27c6`);
/// a third of the excess dies.
// RE-CHECK(formula): the threshold (the code tests excess >= 2) and the
// rounding [orig 48cb:282f]
fn overpopulation(empire: &mut Empire, events: &mut Vec<Event>) {
    let government = empire.planets[PlanetType::Government].count;
    let room =
        i64::from(government) * 300 - i64::from(empire.generals) * 6 - i64::from(empire.agents);
    let excess_agents = (-room).clamp(0, empire.agents.into()) as i32;
    let excess_generals = (-room / 6).clamp(0, empire.generals.into()) as i32;
    let agents = excess_agents / 3;
    let generals = excess_generals / 3;
    if agents > 0 {
        empire.agents -= agents;
        events.push(Event::AgentsKilled { agents });
    }
    if generals > 0 {
        empire.generals -= generals;
        events.push(Event::GeneralsKilled { generals });
    }
}

/// The traders come to empires with many agents for their size, out of
/// protection, that do not have the weapon yet (`6571:2940..`). The
/// original asks only in registered games; the remake is registered.
fn weapon_traders(empire: &Empire, rng: &mut Rng) -> Vec<Offer> {
    let mut offers = Vec::new();
    let reach = empire.agents / (empire.planets.total().saturating_add(200)).max(1);
    for offer in [
        Offer::Nuclear { trader: 0 },
        Offer::Chemicals,
        Offer::Psionic,
    ] {
        if reach > rng.rnd(20) && empire.weapons & offer.bit() == 0 && empire.turn > 0 {
            offers.push(match offer {
                Offer::Nuclear { .. } => Offer::Nuclear {
                    trader: rng.rnd(5) as u8,
                },
                other => other,
            });
        }
    }
    offers
}

/// `rnd(1000) <= n`: an n + 1 in 1000 chance.
fn chance(rng: &mut Rng, n: i32) -> bool {
    rng.rnd(1000) <= n
}

/// The random events of one pirate team (`6571:00ac`), each an
/// independent check.
fn random_events(
    empire: &mut Empire,
    galaxy: &Galaxy,
    pirate: &mut Pirate,
    rng: &mut Rng,
    events: &mut Vec<Event>,
) {
    let out_of_protection = empire.turn > 0;
    let planets = empire.planets.total();

    // 1. A revolt, at the middle of the day's turns, of a big empire.
    let big = galaxy.planet_master == Some(empire.number) || planets / 100 > pirate.planet_total();
    if empire.turns_used == galaxy.settings.turns_per_interval / 2 && out_of_protection && big {
        // The "Revolt" screen, 1 time in 5.
        rng.rnd(5);
        let tax = i32::from(empire.tax_rate);
        let mut revolted = 0;
        for t in PlanetType::ALL {
            let count = empire.planets[t].count;
            let c = count.min(300);
            let most = (c * (tax / 10) / 100).min(20);
            let lost = rng.rnd(most).clamp(0, (count - 1).max(0));
            empire.planets[t].count -= lost;
            pirate.planets[t as usize] += lost;
            revolted += lost;
        }
        if revolted > 0 {
            let leader = match rng.rnd(40) {
                n @ 0..=6 => Leader::Named(n as u8),
                // The original: only in a remote session.
                7 => Leader::Sysop,
                _ => Leader::Pirate,
            };
            events.push(Event::Revolt {
                planets: revolted,
                leader,
            });
        }
    }

    // The other events strike only empires worth a twentieth of the team.
    if empire.net_worth() <= pirate.net_worth() / 20 {
        return;
    }

    // 2. Thieves.
    if rng.rnd(5) == 0 && planets > 60 && out_of_protection {
        let credits = rng.rnd(100).saturating_mul(empire.money.max(0) / 10_000);
        if credits > 0 {
            empire.money = money::debit(empire.money, credits);
            pirate.credits = money::credit(pirate.credits, credits);
            events.push(Event::CreditsStolen { credits });
        }
    }
    // 3. Cruisers stolen.
    if rng.rnd(45) == 0 && empire.net_worth() > 10_000 && out_of_protection {
        let cruisers = empire.heavy_cruisers.saturating_mul(rng.rnd(10)) / 100;
        if cruisers > 0 && cruisers <= empire.heavy_cruisers / 5 {
            empire.heavy_cruisers -= cruisers;
            pirate.heavy_cruisers = pirate.heavy_cruisers.saturating_add(cruisers);
            events.push(Event::CruisersStolen { cruisers });
        }
    }
    // 4. Aunt Edna.
    if rng.rnd(45) == 0 && empire.net_worth() < 100_000 {
        let cruisers = rng.rnd(planets.saturating_mul(10));
        if cruisers > 0 {
            empire.heavy_cruisers = empire.heavy_cruisers.saturating_add(cruisers);
            events.push(Event::AuntEdna { cruisers });
        }
    }
    // 5. Riots against high taxes.
    let tax = i32::from(empire.tax_rate);
    if tax * tax > rng.rnd(8000) && empire.population > 500 && planets > 0 {
        let mut killed = rng.rnd(tax).saturating_mul(empire.population / 200);
        let ratio = empire.score.saturating_mul(3) / planets;
        if ratio > 100 {
            killed /= 2;
        }
        if ratio > 50 {
            killed -= killed / 5;
        }
        if ratio > 10 {
            killed -= killed / 11;
        }
        if ratio > 1 {
            killed -= killed / 17;
        }
        if killed > 0 {
            empire.population -= killed.min(empire.population);
            // RE-CHECK(logic): the violence line is taken as shown only
            // when the violence rose [orig 6571:0d47]
            let violence = empire.violence < 7;
            if violence {
                empire.violence_up();
                if rng.rnd(3) == 0 {
                    empire.violence_up();
                }
                if rng.rnd(7) == 0 {
                    empire.violence_up();
                }
            }
            events.push(Event::TaxRiots {
                millions: killed,
                violence,
            });
        }
    }
    // 6. Food lost, to a creature or to the pirates.
    if rng.rnd(30) == 0 && planets > 30 && out_of_protection {
        let megatons = rng.rnd(100).saturating_mul(empire.food.max(0) / 700);
        if megatons > 0 {
            empire.food -= megatons;
            match rng.rnd(10) {
                // 4: the Sysop (the original: only in a remote session;
                // otherwise the pirates take it).
                eater @ 0..=4 => events.push(Event::FoodEaten {
                    megatons,
                    eater: eater as u8,
                }),
                _ => {
                    pirate.food = pirate.food.saturating_add(megatons);
                    events.push(Event::FoodStolen { megatons });
                }
            }
        }
    }
    let food_planets = empire.planets[PlanetType::Food].count;
    let petroleum = empire.planets[PlanetType::Petroleum].count;
    let supply = empire.planets[PlanetType::Supply].count;
    // 8. Harsh weather.
    if chance(rng, 50) && food_planets >= 100 && out_of_protection {
        let megatons = food_planets.saturating_mul(rng.rnd(5000) / 3);
        if megatons > 0 && empire.food >= megatons {
            empire.food -= megatons;
            events.push(Event::HarshWeather { megatons });
        }
    }
    // 9. A birthday.
    if chance(rng, 30) {
        let megatons = rng.rnd(5000);
        let food = rng.rnd(5) as u8;
        if megatons > 0 {
            empire.food = empire.food.saturating_add(megatons);
            events.push(Event::Birthday { megatons, food });
        }
    }
    // 10. A pumping accident.
    if chance(rng, 30) && petroleum >= 10 && out_of_protection {
        let exatons = rng.rnd(petroleum) / 3;
        if exatons > 0 {
            empire.pollution = empire.pollution.saturating_add(exatons);
            events.push(Event::PumpingAccident { exatons });
        }
    }
    // 11. An advisor burped.
    if chance(rng, 10) && petroleum >= 100 && out_of_protection {
        let exatons = rng.rnd(petroleum) / 10;
        if exatons > 0 {
            empire.pollution = empire.pollution.saturating_add(exatons);
            events.push(Event::AdvisorBurped { exatons });
        }
    }
    // 12. Deserters, to the pirates.
    if chance(rng, 50) && supply >= 5 && out_of_protection {
        let soldiers = rng.rnd(25).saturating_mul(supply / 3).min(empire.soldiers);
        if soldiers > 0 {
            empire.soldiers -= soldiers;
            pirate.soldiers = pirate.soldiers.saturating_add(soldiers);
            events.push(Event::Deserters { soldiers });
        }
    }
    // 13. Recruits.
    if chance(rng, 10) {
        let soldiers = planets.saturating_mul(5);
        if soldiers > 0 {
            empire.soldiers = empire.soldiers.saturating_add(soldiers);
            events.push(Event::Recruits { soldiers });
        }
    }
    // 14..16. Generals lost.
    for (n, event) in [
        (50, Event::GeneralCaptured),
        (10, Event::GeneralHanged),
        (10, Event::GeneralBungee),
    ] {
        if chance(rng, n) && empire.generals >= 50 && out_of_protection {
            empire.generals -= 1;
            if event == Event::GeneralCaptured {
                pirate.generals = pirate.generals.saturating_add(1);
            }
            events.push(event);
        }
    }
    // 17. Agents captured.
    if chance(rng, 30) && empire.agents >= 500 && out_of_protection {
        // RE-CHECK(formula): "agents / 20, 200 above 3000 agents" as read
        // [orig 6571:1a90]
        let most = if empire.agents > 3000 {
            200
        } else {
            empire.agents / 20
        };
        let agents = rng.rnd(most).min(empire.agents);
        if agents > 0 {
            empire.agents -= agents;
            pirate.agents = pirate.agents.saturating_add(agents);
            events.push(Event::AgentsCaptured { agents });
        }
    }
    // 18. Soldiers forced to join the pirates.
    if chance(rng, 50) && empire.soldiers >= 1000 && out_of_protection {
        let soldiers = rng.rnd(empire.soldiers / 20);
        if soldiers > 0 {
            empire.soldiers -= soldiers;
            pirate.soldiers = pirate.soldiers.saturating_add(soldiers);
            events.push(Event::SoldiersForced { soldiers });
        }
    }
    // 19. Planets lost (`6571:1d2e`): a 179th of each type at most.
    if rng.rnd(90) == 0 && planets > 90 && out_of_protection {
        let mut lost = [0; PlanetType::COUNT];
        for t in PlanetType::ALL {
            let count = empire.planets[t].count;
            let loss = rng.rnd(count / 179).max(0);
            // The original checks the loss against a hundredth of the type
            // (it never exceeds it).
            if loss <= count / 100 {
                empire.planets[t].count -= loss;
                lost[t as usize] = loss;
            }
        }
        let total: i32 = lost.iter().sum();
        if total > 0 {
            // The "Planets" screen, 1 time in 15.
            rng.rnd(15);
            let cause = match rng.rnd(19) {
                n @ 0..=8 => Some(n as u8),
                _ => {
                    for (t, n) in lost.iter().enumerate() {
                        pirate.planets[t] += n;
                    }
                    None
                }
            };
            events.push(Event::Disaster {
                planets: total,
                cause,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::galaxy::GalaxySettings;
    use crate::samples;

    fn galaxy() -> Galaxy {
        Galaxy::new("Test".into(), GalaxySettings::default(), 70_000, 44, 1_000)
    }

    #[test]
    fn the_research_table_is_the_original_file() {
        assert_eq!(RESEARCH.len(), 41);
        assert_eq!(RESEARCH[0], research(150, Ore, 1, 20));
        assert_eq!(RESEARCH[19].amount, -20, "Bill Gates");
        assert_eq!(RESEARCH[40], research(50, Urban, 2, 30));
    }

    #[test]
    fn research_pays_for_a_better_production() {
        let mut empire = samples::turn5();
        empire.research = 1_000_000;
        let mut found = false;
        for seed in 0..200 {
            let mut e = empire.clone();
            let mut events = Vec::new();
            research_planets(&mut e, &mut Rng::new(seed, 1), &mut events);
            if let [Event::Research { index }] = events[..] {
                let r = RESEARCH[index];
                let before = &empire.planets[r.planet];
                let after = &e.planets[r.planet];
                let cost = before.count * r.cost;
                assert_eq!(e.research, empire.research - cost);
                if r.raises_base {
                    assert_eq!(after.base_production, before.base_production + r.amount);
                } else {
                    assert_eq!(
                        after.current_production,
                        before.current_production + r.amount
                    );
                }
                found = true;
            }
        }
        assert!(found);
    }

    #[test]
    fn crowded_government_planets_lose_a_third_of_the_excess() {
        let mut empire = samples::turn5();
        empire.planets[PlanetType::Government].count = 1;
        empire.generals = 0;
        empire.agents = 600;
        let mut events = Vec::new();
        overpopulation(&mut empire, &mut events);
        // Room for 300 agents: 300 too many, 100 die.
        assert_eq!(events, [Event::AgentsKilled { agents: 100 }]);
        assert_eq!(empire.agents, 500);

        empire.agents = 0;
        empire.generals = 80;
        let mut events = Vec::new();
        overpopulation(&mut empire, &mut events);
        // 300 - 480 = -180: 30 generals too many, 10 die.
        assert_eq!(events, [Event::GeneralsKilled { generals: 10 }]);
    }

    #[test]
    fn the_mothership_comes_with_10000_research_points() {
        let g = galaxy();
        let mut found = false;
        for seed in 0..20 {
            let mut empire = samples::turn5();
            empire.research = 10_000;
            let report = run(&mut empire, &g, &mut [], &mut Rng::new(seed, 2));
            if report.events.contains(&Event::Mothership) {
                assert_ne!(empire.weapons & weapon::MOTHERSHIP, 0);
                found = true;
            }
        }
        assert!(found);
    }

    #[test]
    fn traders_come_to_empires_with_many_agents() {
        let mut empire = samples::turn5();
        empire.turn = 3;
        empire.agents = 0;
        assert!(weapon_traders(&empire, &mut Rng::new(1, 1)).is_empty());
        empire.agents = 1_000_000;
        let offers = weapon_traders(&empire, &mut Rng::new(1, 1));
        assert_eq!(offers.len(), 3);
        assert!(matches!(offers[0], Offer::Nuclear { trader: 0..=4 }));
        empire.weapons = weapon::CHEMICALS;
        let offers = weapon_traders(&empire, &mut Rng::new(1, 1));
        assert!(!offers.contains(&Offer::Chemicals));
        empire.turn = 0;
        assert!(weapon_traders(&empire, &mut Rng::new(1, 1)).is_empty());
    }

    #[test]
    fn a_purchase_takes_the_money_then_the_bank() {
        let mut g = galaxy();
        let mut empire = samples::turn5();
        empire.money = 1_000_000;
        empire.bank = 5_000_000;
        let offer = Offer::Nuclear { trader: 1 };
        assert!(offer.affordable(&empire, &g));
        assert!(offer.bank_can_pay(&empire, &g));
        offer.buy(&mut empire, &mut g, false);
        assert_eq!((empire.money, empire.bank), (0, 3_000_000));
        assert_ne!(empire.weapons & weapon::NUCLEAR_BOMB, 0);
        Offer::Chemicals.buy(&mut empire, &mut g, true);
        assert_eq!((empire.money, empire.bank), (0, 2_000_000));
        let price = g.psionic_price;
        empire.bank = price;
        Offer::Psionic.buy(&mut empire, &mut g, true);
        assert_eq!(g.psionic_price, price * 3 + 1_000_000);
        assert!(!Offer::Psionic.affordable(&empire, &g));
    }

    #[test]
    fn pirates_strike_only_empires_worth_a_twentieth_of_them() {
        let g = galaxy();
        let mut team = pirate::create_teams(0, &mut Rng::new(1, 1)).remove(0);
        team.soldiers = 10_000_000;
        let mut empire = samples::turn5();
        empire.turn = 10;
        empire.tax_rate = 90;
        empire.population = 100_000;
        for seed in 0..300 {
            let mut e = empire.clone();
            let mut events = Vec::new();
            random_events(
                &mut e,
                &g,
                &mut team.clone(),
                &mut Rng::new(seed, 3),
                &mut events,
            );
            assert!(events.is_empty(), "{events:?}");
        }
        // A team of no worth: riots at 90 % taxes come often.
        team.soldiers = 0;
        let riots = (0..300)
            .filter(|seed| {
                let mut events = Vec::new();
                random_events(
                    &mut empire.clone(),
                    &g,
                    &mut team.clone(),
                    &mut Rng::new(*seed, 3),
                    &mut events,
                );
                events.iter().any(|e| matches!(e, Event::TaxRiots { .. }))
            })
            .count();
        assert!(riots > 100, "{riots}");
    }

    #[test]
    fn the_sysop_eats_food_and_leads_revolts() {
        let mut g = galaxy();
        let mut empire = samples::turn5();
        empire.turn = 10;
        empire.tax_rate = 100;
        empire.food = 1_000_000;
        empire.turns_used = g.settings.turns_per_interval / 2;
        for t in PlanetType::ALL {
            empire.planets[t].count = 300;
        }
        g.planet_master = Some(empire.number);
        let team = pirate::create_teams(0, &mut Rng::new(1, 1)).remove(0);
        let (mut ate, mut led) = (false, false);
        for seed in 0..5000 {
            let (mut e, mut p) = (empire.clone(), team.clone());
            let mut events = Vec::new();
            random_events(&mut e, &g, &mut p, &mut Rng::new(seed, 5), &mut events);
            for event in &events {
                match event {
                    Event::FoodEaten { eater: 4, .. } => {
                        assert_eq!(p.food, 0, "the food is lost, not stolen");
                        ate = true;
                    }
                    Event::Revolt {
                        leader: Leader::Sysop,
                        ..
                    } => led = true,
                    _ => {}
                }
            }
        }
        assert!(ate && led);
    }

    #[test]
    fn stolen_things_go_to_the_pirates() {
        let g = galaxy();
        let mut empire = samples::turn5();
        empire.turn = 10;
        empire.tax_rate = 0;
        empire.soldiers = 50_000;
        empire.agents = 5_000;
        empire.generals = 100;
        let team = pirate::create_teams(0, &mut Rng::new(1, 1)).remove(0);
        let mut seen = 0;
        for seed in 0..2000 {
            let (mut e, mut p) = (empire.clone(), team.clone());
            let mut events = Vec::new();
            random_events(&mut e, &g, &mut p, &mut Rng::new(seed, 4), &mut events);
            for event in &events {
                match *event {
                    Event::SoldiersForced { soldiers } | Event::Deserters { soldiers } => {
                        assert!(p.soldiers >= soldiers);
                        seen += 1;
                    }
                    Event::AgentsCaptured { agents } => {
                        assert!(agents < 200);
                        assert_eq!(p.agents, agents);
                        seen += 1;
                    }
                    Event::GeneralCaptured => assert_eq!(p.generals, 1),
                    _ => {}
                }
            }
        }
        assert!(seen > 50, "{seen}");
    }
}
