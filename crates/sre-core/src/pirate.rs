//! The pirate teams (`docs/formats/pirate.md`, segment `4b5f`): nine teams
//! that grow every hour, take what random events steal, and can be raided.

use crate::MAX_EMPIRES;
use crate::planets::PlanetType;
use crate::rng::Rng;

pub const TEAMS: usize = 9;

/// First words of the generated names (`4b5f:088b`), 19 of them.
pub const FIRST_WORDS: usize = 19;
/// Second words, 17 of them.
pub const SECOND_WORDS: usize = 17;

/// The teams' colors, by team number (`DS:2e3c`).
const COLORS: [u8; TEAMS] = [10, 15, 3, 11, 9, 13, 12, 14, 6];

/// One pirate team (262 bytes in `PIRATE.II`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pirate {
    /// `+0x20`: 1..9.
    pub number: usize,
    /// `+0x00`: the name, as two word indexes (the words are texts, shown
    /// in the player's language).
    pub first_word: u8,
    pub second_word: u8,
    /// `+0x8F`: ANSI color 0..15.
    pub color: u8,
    /// `+0x22`: time of the last hourly growth.
    pub last_growth: i64,
    /// `+0x90`
    pub credits: i32,
    /// `+0x94`
    pub food: i32,
    /// `+0x98`
    pub soldiers: i32,
    /// `+0x9C`
    pub fighters: i32,
    /// `+0xA0`
    pub defense_stations: i32,
    /// `+0xA4`
    pub heavy_cruisers: i32,
    /// `+0xA8`
    pub carriers: i32,
    /// `+0xAC`
    pub generals: i32,
    /// `+0xB0`
    pub agents: i32,
    /// `+0xB4`: planets by type, taken in revolts.
    pub planets: [i32; PlanetType::COUNT],
    /// `+0xD4`: the team's grudge against each empire, by slot: raised by
    /// each raid, it weighs the team's pick for that empire's random events.
    pub grudges: [i16; MAX_EMPIRES],
}

/// The nine teams of a new galaxy (`4b5f:088b`): the names start at random
/// in both word lists and step through each by a random stride.
pub fn create_teams(now: i64, rng: &mut Rng) -> Vec<Pirate> {
    let mut first = rng.rnd(FIRST_WORDS as i32);
    let mut second = rng.rnd(SECOND_WORDS as i32);
    // Strides coprime with the list lengths; both are primes.
    let first_step = rng.rnd(FIRST_WORDS as i32 - 1) + 1;
    let second_step = rng.rnd(SECOND_WORDS as i32 - 1) + 1;
    (1..=TEAMS)
        .map(|number| {
            let pirate = Pirate {
                number,
                first_word: first as u8,
                second_word: second as u8,
                color: COLORS[number - 1],
                last_growth: now,
                credits: 0,
                food: 0,
                soldiers: 0,
                fighters: 0,
                defense_stations: 0,
                heavy_cruisers: 0,
                carriers: 0,
                generals: 0,
                agents: 0,
                planets: [0; PlanetType::COUNT],
                grudges: [0; MAX_EMPIRES],
            };
            first = (first + first_step) % FIRST_WORDS as i32;
            second = (second + second_step) % SECOND_WORDS as i32;
            pirate
        })
        .collect()
}

impl Pirate {
    /// `4b5f:01ed`
    pub fn planet_total(&self) -> i32 {
        self.planets.iter().sum()
    }

    /// `4b5f:022f`
    pub fn net_worth(&self) -> i32 {
        self.planet_total() * 10
            + self.credits / 100_000
            + self.agents * 7
            + self.soldiers
            + self.fighters
            + self.food / 10_000
            + self.heavy_cruisers * 3
            + self.defense_stations * 2
            + self.carriers * 2
            + self.generals * 5
    }

    fn count(&self, t: PlanetType) -> i32 {
        self.planets[t as usize]
    }

    /// One hour of growth (`4b5f:034a`): each stock grows while below its
    /// cap, higher-numbered teams growing bigger.
    pub fn grow(&mut self, rng: &mut Rng) {
        let n = self.number as i32;
        let supply = self.count(PlanetType::Supply);
        let grow = |stock: &mut i32, cap: i32, amount: i32| {
            if *stock < cap {
                *stock = stock.saturating_add(amount);
            }
        };
        let r = rng.rnd(100);
        grow(&mut self.soldiers, n * 3000, r + supply * 5 / 10);
        let r = rng.rnd(100);
        grow(&mut self.fighters, n * 3000, r + supply * 4 / 10);
        let r = rng.rnd(100);
        grow(&mut self.heavy_cruisers, n * 3000, r + supply / 10);
        let r = rng.rnd(100);
        grow(&mut self.defense_stations, n * 3000, r + supply * 4 / 10);
        let r = rng.rnd(10);
        grow(&mut self.carriers, n * 300, r + supply * 2 / 10);
        let r = rng.rnd(10);
        grow(&mut self.generals, n * 300, r + supply * 2 / 10);
        let r = rng.rnd(10);
        grow(&mut self.agents, n * 500, r);
        let r = rng.rnd(30);
        grow(
            &mut self.food,
            n * 10_000_000,
            r + self.count(PlanetType::Food) * 6,
        );
        let income = n * 10_000
            + self.count(PlanetType::Petroleum) * 230
            + self.count(PlanetType::Education) * 50
            + self.count(PlanetType::Tourism) * 260
            + self.count(PlanetType::Ore) * 210
            + self.count(PlanetType::Urban) * 70;
        grow(&mut self.credits, n * 10_000_000, income);
        let government = self.count(PlanetType::Government);
        grow(&mut self.agents, n * 10_000, government * 2);
    }
}

/// The hourly maintenance's growth: every team whose own stamp is at least
/// an hour old grows once and is stamped `now`, however long it waited
/// (`4b5f:0398`, `4b5f:03ad`).
pub fn grow_all(pirates: &mut [Pirate], now: i64, rng: &mut Rng) {
    for pirate in pirates.iter_mut() {
        if now - pirate.last_growth >= 3_600 {
            pirate.grow(rng);
            pirate.last_growth = now;
        }
    }
}

/// The team picked for an empire's random events (`6571:230c`): weighted by
/// its grudge against that empire; team 1 when no team has one.
// RE-CHECK(formula): the weights are taken as the grudges themselves; with
// none the original falls back to team 1 [orig 6571:230c]
pub fn pick_for(pirates: &[Pirate], empire: usize, rng: &mut Rng) -> usize {
    let total: i32 = pirates
        .iter()
        .map(|p| i32::from(p.grudges[empire].max(0)))
        .sum();
    if total == 0 {
        return 0;
    }
    let mut roll = rng.rnd(total);
    for (i, p) in pirates.iter().enumerate() {
        roll -= i32::from(p.grudges[empire].max(0));
        if roll < 0 {
            return i;
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nine_teams_with_distinct_names_and_the_original_colors() {
        let teams = create_teams(1_000, &mut Rng::new(3, 3));
        assert_eq!(teams.len(), 9);
        assert_eq!(teams[0].color, 10);
        assert_eq!(teams[8].color, 6);
        let names: std::collections::HashSet<_> =
            teams.iter().map(|p| (p.first_word, p.second_word)).collect();
        assert_eq!(names.len(), 9);
        assert!(teams.iter().all(|p| (p.first_word as usize) < FIRST_WORDS));
        assert_eq!(teams[4].net_worth(), 0);
    }

    #[test]
    fn teams_grow_every_hour_up_to_their_caps() {
        let mut teams = create_teams(0, &mut Rng::new(1, 1));
        let mut rng = Rng::new(2, 2);
        grow_all(&mut teams, 3_600 * 5 + 1, &mut rng);
        assert_eq!(teams[0].last_growth, 3_600 * 5);
        // Team 1: 10,000 credits an hour; team 9: 90,000.
        assert_eq!(teams[0].credits, 50_000);
        assert_eq!(teams[8].credits, 450_000);
        assert!(teams[0].soldiers > 0 && teams[0].soldiers < 500);
        teams[0].soldiers = 3_000;
        teams[0].grow(&mut rng);
        assert_eq!(teams[0].soldiers, 3_000, "at its cap");
    }

    #[test]
    fn the_team_with_a_grudge_is_picked() {
        let mut teams = create_teams(0, &mut Rng::new(1, 1));
        assert_eq!(pick_for(&teams, 4, &mut Rng::new(0, 0)), 0);
        teams[6].grudges[4] = 3;
        for seed in 0..20 {
            assert_eq!(pick_for(&teams, 4, &mut Rng::new(seed, 0)), 6);
        }
        teams[2].grudges[4] = 3;
        let picks: std::collections::HashSet<_> =
            (0..50).map(|s| pick_for(&teams, 4, &mut Rng::new(s, 0))).collect();
        assert_eq!(picks, [2, 6].into_iter().collect());
    }
}
