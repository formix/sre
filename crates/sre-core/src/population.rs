//! Population, turn step 22 (`docs/game/population.md`).

use crate::empire::Empire;
use crate::planets::PlanetType;
use crate::rng::Rng;

/// What the population report prints, in millions; each line only when
/// its value is positive.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PopulationReport {
    pub born: i32,
    /// Including `pollution_deaths`.
    pub died: i32,
    pub pollution_deaths: i32,
    pub immigrated: i32,
    pub emigrated: i32,
    pub net_change: i32,
    /// "Your people love thee and hope you rule forever!" (no other effect).
    pub love_thee: bool,
}

/// `5f37:0000`. The random draws come in this order: births, deaths, then
/// the "people love thee" roll.
// RE-CHECK(formula): read from the disassembly; one turn checked only in
// size (turn5 -> turn6: +249 inside +246..+284) [orig 5f37:0000]
pub fn grow(empire: &mut Empire, rng: &mut Rng) -> PopulationReport {
    let pop = empire.population;
    let planets = empire.planets.total();
    let state = i32::from(empire.violence);
    let tax = i32::from(empire.tax_rate);
    let pollution = empire.pollution;
    let count = |t: PlanetType| empire.planets.count(t);

    let mut births = (pop + count(PlanetType::Urban) * 101 + planets / 2) / (rng.rnd(10) + 23) + 1;

    let mut deaths = pop * (pop / (rng.rnd(10) + 17)) / (planets + 1) / 10;

    let mut emigration = pop * (state * state + 1) / 80;
    emigration += emigration * (tax * tax + 1) / 200;
    emigration += planets * count(PlanetType::Tourism) / 100_000;
    emigration += pollution / 100;

    let education = empire.planets[PlanetType::Education];
    let mut immigration =
        (pop + 36 * education.count * education.current_production) / (state * state + 50);
    immigration = immigration * (100 - tax) * (100 - tax) / 10_000;

    deaths += count(PlanetType::Ore) / 10;
    let mut pollution_deaths = (pollution * 10 / (planets + 1)).max(0);
    deaths += pollution_deaths;

    emigration = emigration.max(0);
    if pop > 2_000_000_000 {
        immigration = 0;
        births = 0;
    }

    // Never lose more people than there are.
    let mut k = 0;
    while emigration + deaths > pop && k < 100 {
        emigration -= emigration / 7;
        deaths -= deaths / 7;
        k += 1;
    }
    while emigration + deaths > pop {
        emigration -= 1;
    }
    deaths = deaths.min(pop);

    let births = births.max(0);
    let deaths = deaths.max(0);
    let immigration = immigration.max(0);
    let emigration = emigration.max(0);
    pollution_deaths = pollution_deaths.min(deaths);

    empire.population = (pop + births + immigration - emigration - deaths).max(0);

    // RE-CHECK(flow): the roll is assumed to be drawn before the conditions
    // are tested [orig 5f37:0000]
    let roll = rng.rnd(10);
    let state = &empire.turn_state;
    let troubled = state.planned_civil_war || state.insurgents || state.army_shortfall;
    let love_thee = roll == 0
        && !troubled
        && empire.pollution == 0
        && empire.coordinator_favor > 0
        && empire.violence == 0;

    PopulationReport {
        born: births,
        died: deaths,
        pollution_deaths,
        immigrated: immigration,
        emigrated: emigration,
        net_change: empire.population - pop,
        love_thee,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::samples;

    #[test]
    fn growth_of_the_turn5_sample_is_in_the_formula_range() {
        // turn5 -> turn6: +249 observed, after production (pollution 328)
        // and the purchase of 57 supply planets; the 100 possible draws
        // give +246..+285.
        let mut lowest = i32::MAX;
        let mut highest = i32::MIN;
        for seed in 0..200 {
            let mut empire = samples::turn5();
            empire.pollution = 328;
            empire.planets[PlanetType::Supply].count += 57;
            let report = grow(&mut empire, &mut Rng::new(seed, 0));
            assert_eq!(report.net_change, empire.population - 1019);
            assert_eq!(
                report.net_change,
                report.born + report.immigrated - report.emigrated - report.died
            );
            lowest = lowest.min(report.net_change);
            highest = highest.max(report.net_change);
        }
        assert!(lowest >= 246 && highest <= 285, "{lowest}..{highest}");
        assert!(lowest <= 249 && 249 <= highest);
    }

    #[test]
    fn people_never_go_below_zero() {
        let mut empire = samples::turn5();
        empire.population = 5;
        empire.pollution = 1_000_000;
        empire.violence = 7;
        let report = grow(&mut empire, &mut Rng::new(1, 1));
        assert!(empire.population >= 0);
        assert!(report.died + report.emigrated <= 5);
        assert!(report.pollution_deaths <= report.died);
    }

    #[test]
    fn a_happy_empire_is_loved_sometimes() {
        let mut loved = 0;
        for seed in 0..200 {
            let mut empire = samples::turn5();
            empire.pollution = 0;
            empire.coordinator_favor = 1;
            if grow(&mut empire, &mut Rng::new(seed, 0)).love_thee {
                loved += 1;
            }
        }
        assert!((5..60).contains(&loved), "{loved}");

        for seed in 0..50 {
            let mut empire = samples::turn5();
            empire.pollution = 0;
            empire.coordinator_favor = 0;
            assert!(!grow(&mut empire, &mut Rng::new(seed, 0)).love_thee);
        }
    }
}
