//! The day's Masters (daily maintenance, `5680:0c52`;
//! `docs/game/maintenance.md`): the Solar Master (score), the Planet Master
//! (planets) and the Weapons Master (net worth), each needing a 50 % lead
//! over everyone else.

use crate::empire::Empire;
use crate::galaxy::Galaxy;
use crate::money;
use crate::treaty::TreatyKind;

/// Tournament points of each title (resources `Points.SolarMaster`,
/// `Points.PlanetMaster`, `Points.WeaponsMaster`, with their defaults).
pub const SOLAR_POINTS: i32 = 5;
pub const PLANET_POINTS: i32 = 1;
pub const WEAPONS_POINTS: i32 = 1;

/// Below these nobody is Master.
const SOLAR_MINIMUM: i32 = 10_000;
const PLANET_MINIMUM: i32 = 300;
const WEAPONS_MINIMUM: i32 = 50_000;

/// A new Weapons Master with more planets than this loses its defense
/// pacts.
const PACT_PLANETS: i32 = 500;

/// One title's outcome, for the news.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Title {
    None,
    /// A new holder (or a holder after a day without one).
    New(usize),
    /// The same holder as yesterday.
    Again(usize),
}

impl Title {
    pub fn holder(self) -> Option<usize> {
        match self {
            Title::None => None,
            Title::New(slot) | Title::Again(slot) => Some(slot),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MastersReport {
    pub solar: Title,
    /// The Solar Master's bonus: ten times the Coordinator's treasury.
    pub solar_bonus: i32,
    pub planet: Title,
    pub weapons: Title,
    /// The new Weapons Master's defense pacts became Neutrality/Peace
    /// Treaties (", and lost some defense pacts").
    pub pacts_lost: bool,
}

/// The holder of one title: a 50 % lead over the minimum and over every
/// other empire; a tie (within the lead) leaves it vacant.
fn choose(empires: &[Empire], minimum: i32, value: impl Fn(&Empire) -> i32) -> Option<usize> {
    let mut best = minimum;
    let mut master = None;
    for empire in empires {
        let v = value(empire);
        if i64::from(v) > i64::from(best) * 3 / 2 {
            master = Some(empire.number);
            best = v;
        } else if v >= best {
            master = None;
            best = v;
        }
    }
    master
}

fn title(previous: Option<usize>, now: Option<usize>) -> Title {
    match now {
        None => Title::None,
        Some(slot) if previous == Some(slot) => Title::Again(slot),
        Some(slot) => Title::New(slot),
    }
}

/// Chooses the day's Masters and rewards them. `empires` are the galaxy's
/// remaining empires, by slot.
// RE-CHECK(formula): the minimums, the 50 % lead and the rewards are read
// from the disassembly, not tested [orig 5680:0c52]
pub fn choose_masters(galaxy: &mut Galaxy, empires: &mut [Empire]) -> MastersReport {
    let solar = choose(empires, SOLAR_MINIMUM, |e| e.score);
    let planet = choose(empires, PLANET_MINIMUM, |e| e.planets.total());
    let weapons = choose(empires, WEAPONS_MINIMUM, Empire::net_worth);
    let mut report = MastersReport {
        solar: title(galaxy.solar_master, solar),
        solar_bonus: 0,
        planet: title(galaxy.planet_master, planet),
        weapons: title(galaxy.weapons_master, weapons),
        pacts_lost: false,
    };
    galaxy.solar_master = solar;
    galaxy.planet_master = planet;
    galaxy.weapons_master = weapons;

    for (holder, points) in [
        (solar, SOLAR_POINTS),
        (planet, PLANET_POINTS),
        (weapons, WEAPONS_POINTS),
    ] {
        if let Some(e) = holder.and_then(|slot| empires.iter_mut().find(|e| e.number == slot)) {
            e.tournament_points = e.tournament_points.saturating_add(points);
        }
    }
    if let Some(e) = solar.and_then(|slot| empires.iter_mut().find(|e| e.number == slot)) {
        // Ten times the treasury, while the treasury only loses 1 %; as in
        // the original.
        let bonus =
            (i64::from(galaxy.coordinator_treasury) * 10).min(i64::from(money::LIMIT)) as i32;
        e.money = money::credit(e.money, bonus);
        galaxy.coordinator_treasury -= galaxy.coordinator_treasury / 100;
        report.solar_bonus = bonus;
    }
    if let Title::New(slot) = report.weapons {
        report.pacts_lost = drop_defense_pacts(empires, slot);
    }
    report
}

/// A new Weapons Master with more than 500 planets (`5680:19b4..1d71`):
/// each treaty carrying an ally contribution becomes a Neutrality/Peace
/// Treaty on both sides, keeping its days.
// RE-CHECK(flow): the contributions are assumed cleared with the change of
// kind [orig 5680:19b4]
fn drop_defense_pacts(empires: &mut [Empire], master: usize) -> bool {
    let Some(index) = empires.iter().position(|e| e.number == master) else {
        return false;
    };
    if empires[index].planets.total() <= PACT_PLANETS {
        return false;
    }
    let mut lost = false;
    for other in 0..crate::MAX_EMPIRES {
        let treaty = empires[index].treaties[other];
        if treaty.soldiers_percent == 0 && treaty.cruisers_percent == 0 {
            continue;
        }
        lost = true;
        for (owner, partner) in [(master, other), (other, master)] {
            if let Some(e) = empires.iter_mut().find(|e| e.number == owner) {
                let entry = &mut e.treaties[partner];
                entry.kind = TreatyKind::NeutralityPeace;
                entry.soldiers_percent = 0;
                entry.cruisers_percent = 0;
            }
        }
    }
    lost
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::galaxy::GalaxySettings;
    use crate::planets::PlanetType;
    use crate::samples;
    use crate::treaty::Treaty;

    fn galaxy() -> Galaxy {
        Galaxy::new("Test".into(), GalaxySettings::default(), 70_000, 100, 0)
    }

    fn empires(scores: &[i32]) -> Vec<Empire> {
        scores
            .iter()
            .enumerate()
            .map(|(i, &score)| {
                let mut e = samples::turn5();
                e.number = i;
                e.score = score;
                e
            })
            .collect()
    }

    #[test]
    fn a_master_needs_a_50_percent_lead() {
        let mut g = galaxy();
        g.coordinator_treasury = 1_000;
        let mut e = empires(&[16_000, 20_000]);
        // 16,000 > 10,000 × 1.5 leads; 20,000 is not 1.5 × 16,000: a tie.
        let report = choose_masters(&mut g, &mut e);
        assert_eq!(report.solar, Title::None);

        let mut e = empires(&[16_000, 30_000]);
        let report = choose_masters(&mut g, &mut e);
        assert_eq!(report.solar, Title::New(1));
        assert_eq!(report.solar_bonus, 10_000);
        assert_eq!(e[1].money, 10_000);
        assert_eq!(e[1].tournament_points, SOLAR_POINTS);
        assert_eq!(g.coordinator_treasury, 990);

        let report = choose_masters(&mut g, &mut e);
        assert_eq!(report.solar, Title::Again(1));
        let mut low = empires(&[14_000]);
        assert_eq!(choose_masters(&mut g, &mut low).solar, Title::None);
        assert_eq!(g.solar_master, None);
    }

    #[test]
    fn planet_and_weapons_masters() {
        let mut g = galaxy();
        let mut e = empires(&[0, 0]);
        // 357 planets each: no lead over the other.
        assert_eq!(choose_masters(&mut g, &mut e).planet, Title::None);
        e[1].planets[PlanetType::Ore].count += 400;
        e[1].soldiers = 80_000;
        let report = choose_masters(&mut g, &mut e);
        assert_eq!(report.planet, Title::New(1));
        assert_eq!(report.weapons, Title::New(1));
        assert_eq!(e[1].tournament_points, PLANET_POINTS + WEAPONS_POINTS);
    }

    #[test]
    fn a_big_new_weapons_master_loses_its_defense_pacts() {
        let mut g = galaxy();
        let mut e = empires(&[0, 0, 0]);
        e[1].planets[PlanetType::Ore].count += 400;
        e[1].soldiers = 80_000;
        let pact = Treaty {
            days_left: 9,
            kind: TreatyKind::ArmedDefense,
            soldiers_percent: 60,
            ..Treaty::default()
        };
        e[1].treaties[2] = pact;
        e[2].treaties[1] = pact;
        e[1].treaties[0] = Treaty {
            days_left: 4,
            kind: TreatyKind::FreeTrade,
            ..Treaty::default()
        };
        let report = choose_masters(&mut g, &mut e);
        assert!(report.pacts_lost);
        for treaty in [e[1].treaties[2], e[2].treaties[1]] {
            assert_eq!(
                (treaty.kind, treaty.days_left, treaty.soldiers_percent),
                (TreatyKind::NeutralityPeace, 9, 0)
            );
        }
        assert_eq!(e[1].treaties[0].kind, TreatyKind::FreeTrade);
        // Only when the title is new.
        e[1].treaties[2] = pact;
        assert!(!choose_masters(&mut g, &mut e).pacts_lost);
    }
}
