//! Civil war, riots and the Coordinator's aid, turn step 25
//! (`docs/game/civil-war.md`).

use crate::empire::{Empire, Military};
use crate::galaxy::Galaxy;
use crate::planets::PlanetType;

/// Words for a planned civil war (`DS:205e..2076`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CivilWarSize {
    /// < 20 % of the planets
    Minor,
    /// < 30 %
    Small,
    /// < 50 %
    Large,
    /// < 70 %
    Major,
    Disastrous,
}

/// Words for riots (`DS:209a..20b0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RiotSize {
    /// < 10 %
    Inconsequential,
    /// < 20 %
    Minor,
    Major,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Uprising {
    /// Unpaid planets ("Without money, your empire plunges into a ... CIVIL
    /// WAR!").
    CivilWar(CivilWarSize),
    /// Starving people ("Your people are in riots due to food shortages").
    Riots(RiotSize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CivilWarReport {
    pub uprising: Uprising,
    /// Share of the empire lost, %.
    pub percent: i32,
    pub planets_lost: i32,
    pub people_killed: i32,
    pub military_lost: Military,
    /// The Coordinator offers funds to recover (accept with
    /// [`accept_aid`]).
    pub aid_offered: bool,
}

/// Turn step 25 (`44e1:07cc`): the civil war planned by unpaid planets, or
/// riots of starving people. `None` when neither was flagged.
pub fn run(empire: &mut Empire, galaxy: &mut Galaxy) -> Option<CivilWarReport> {
    let state = empire.turn_state.clone();
    let (uprising, percent, planets_lost, people_killed) = if state.planned_civil_war {
        // RE-CHECK(formula): read from the disassembly, not tested
        // [orig 44e1:07cc]
        empire.violence_up();
        let mut lost = 0;
        for (i, t) in PlanetType::ALL.into_iter().enumerate() {
            let loss = state.civil_war_plan[i].min(empire.planets.count(t)).max(0);
            galaxy.planets_market += loss;
            empire.planets[t].count -= loss;
            lost += loss;
        }
        // The share is of the planets left, so it can pass 100 %; the
        // remake caps the losses at everything (the original would have
        // gone negative).
        // RE-CHECK(formula): no cap in the original [orig 44e1:07cc]
        let planets = empire.planets.total();
        let percent = if planets > 0 {
            lost * 100 / planets
        } else {
            100
        };
        let killed = empire.population * percent.min(100) / 100;
        empire.population -= killed;
        let size = match percent {
            ..20 => CivilWarSize::Minor,
            20..30 => CivilWarSize::Small,
            30..50 => CivilWarSize::Large,
            50..70 => CivilWarSize::Major,
            _ => CivilWarSize::Disastrous,
        };
        (Uprising::CivilWar(size), percent.min(100), lost, killed)
    } else if state.insurgents {
        // Verified (issue #1): the population is the one after this turn's
        // growth.
        let percent = if empire.population > 0 {
            (state.insurgent_strength * 100 / empire.population).clamp(0, 30)
        } else {
            30
        };
        let killed = empire.population * percent / 100;
        empire.population -= killed;
        empire.violence_up();
        let mut lost = 0;
        for (_, group) in empire.planets.iter_mut() {
            let loss = group.count * percent / 100;
            group.count -= loss;
            lost += loss;
        }
        galaxy.planets_market += lost;
        let size = match percent {
            ..10 => RiotSize::Inconsequential,
            10..20 => RiotSize::Minor,
            _ => RiotSize::Major,
        };
        (Uprising::Riots(size), percent, lost, killed)
    } else {
        return None;
    };
    let military_lost = empire.lose_military(percent);
    Some(CivilWarReport {
        uprising,
        percent,
        planets_lost,
        people_killed,
        military_lost,
        aid_offered: aid_offered(empire, percent),
    })
}

/// The Coordinator offers recovery funds ("The Galactic Coordinator offers
/// to give you some funds to recover from the civil war").
// RE-CHECK(formula): read from the disassembly, not tested [orig 44e1:07cc]
fn aid_offered(empire: &Empire, percent: i32) -> bool {
    empire.coordinator_favor >= 25
        && percent > 25
        && empire.money + empire.bank < 100_000_000
        && empire.soldiers
            + empire.fighters
            + empire.defense_stations
            + empire.heavy_cruisers
            + empire.agents
            < 2000
        && empire.planets.total() < 300
}

/// Accepting the aid: favor − 25, and credits growing with the favor and
/// the planets left. Returns the credits received.
pub fn accept_aid(empire: &mut Empire) -> i32 {
    let favor = empire.coordinator_favor;
    empire.coordinator_favor -= 25;
    let amount = favor.min(100) * empire.planets.total() * 15;
    empire.money += amount;
    amount
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::galaxy::GalaxySettings;
    use crate::samples;

    fn galaxy() -> Galaxy {
        Galaxy::new("Test".into(), GalaxySettings::default(), 70_000, 100, 0)
    }

    #[test]
    fn nothing_happens_without_a_flag() {
        let mut empire = samples::turn5();
        assert_eq!(run(&mut empire, &mut galaxy()), None);
        assert_eq!(empire, samples::turn5());
    }

    #[test]
    fn the_starvation_riot_of_issue_1() {
        // 15 hungry, 316 M after growth: 4 %; 12 M killed, 5 planets
        // (Tourism 1, Food 2, Research 1, Urban 1), 4 of 106 heavy
        // cruisers; violence 0 -> 1, "inconsequential".
        let mut empire = samples::turn5();
        empire.population = 316;
        empire.heavy_cruisers = 106;
        for (t, count) in [
            (PlanetType::Petroleum, 15),
            (PlanetType::Education, 3),
            (PlanetType::Tourism, 34),
            (PlanetType::Food, 50),
            (PlanetType::Research, 25),
            (PlanetType::Ore, 9),
            (PlanetType::Government, 1),
            (PlanetType::Urban, 25),
            (PlanetType::Supply, 0),
            (PlanetType::AntiPollution, 0),
        ] {
            empire.planets[t].count = count;
        }
        empire.turn_state.insurgents = true;
        empire.turn_state.insurgent_strength = 15;
        let mut g = galaxy();
        let report = run(&mut empire, &mut g).unwrap();
        assert_eq!(report.uprising, Uprising::Riots(RiotSize::Inconsequential));
        assert_eq!(report.percent, 4);
        assert_eq!(report.people_killed, 12);
        assert_eq!(empire.population, 304);
        assert_eq!(report.planets_lost, 5);
        assert_eq!(empire.planets.count(PlanetType::Food), 48);
        assert_eq!(report.military_lost.heavy_cruisers, 4);
        assert_eq!(empire.violence, 1);
        assert_eq!(g.planets_market, 105);
        assert!(!report.aid_offered);
    }

    #[test]
    fn riots_are_capped_at_30_percent() {
        let mut empire = samples::turn5();
        empire.turn_state.insurgents = true;
        empire.turn_state.insurgent_strength = empire.population;
        let report = run(&mut empire, &mut galaxy()).unwrap();
        assert_eq!(report.percent, 30);
        assert_eq!(report.uprising, Uprising::Riots(RiotSize::Major));
    }

    #[test]
    fn a_planned_civil_war_takes_the_planned_planets() {
        let mut empire = samples::turn5();
        empire.turn_state.planned_civil_war = true;
        empire.turn_state.civil_war_plan = [40, 5, 30, 10, 5, 5, 0, 5, 5, 0];
        let mut g = galaxy();
        let report = run(&mut empire, &mut g).unwrap();
        assert_eq!(report.planets_lost, 105);
        assert_eq!(empire.planets.total(), 252);
        // 105 × 100 / 252 = 41 % of the planets left
        assert_eq!(report.percent, 41);
        assert_eq!(report.uprising, Uprising::CivilWar(CivilWarSize::Large));
        assert_eq!(report.people_killed, 1019 * 41 / 100);
        assert_eq!(g.planets_market, 205);
    }

    #[test]
    fn the_coordinator_helps_a_small_ruined_empire() {
        let mut empire = samples::turn5();
        for (_, group) in empire.planets.iter_mut() {
            group.count /= 2;
        }
        empire.coordinator_favor = 40;
        empire.turn_state.planned_civil_war = true;
        empire.turn_state.civil_war_plan = [30, 0, 30, 0, 0, 0, 0, 0, 0, 0];
        let report = run(&mut empire, &mut galaxy()).unwrap();
        assert!(report.aid_offered, "{report:?}");
        let planets = empire.planets.total();
        assert_eq!(accept_aid(&mut empire), 40 * planets * 15);
        assert_eq!(empire.coordinator_favor, 15);
    }
}
