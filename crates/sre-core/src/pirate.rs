//! The pirate teams (`docs/formats/pirate.md`, segment `4b5f`): nine teams
//! that grow every hour, take what random events steal, and can be raided.

use crate::MAX_EMPIRES;
use crate::empire::Empire;
use crate::money;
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

/// The teams are created when the galaxy has none (`4b5f:088b` creates
/// them whenever team 1 is not a valid team).
pub fn ensure_teams(pirates: &mut Vec<Pirate>, now: i64, rng: &mut Rng) {
    if pirates.is_empty() {
        *pirates = create_teams(now, rng);
    }
}

/// An empire left the galaxy: the next one in its slot starts without
/// grudges.
// RE-CHECK(logic): whether the original clears them [orig 4b5f:0090]
pub fn forget_empire(pirates: &mut [Pirate], slot: usize) {
    for pirate in pirates {
        pirate.grudges[slot] = 0;
    }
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
        let food = rng.rnd(30) + self.count(PlanetType::Food) * 6;
        grow(&mut self.food, n * 10_000_000, food);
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

/// The fleet of a pirate raid ("Specify your attack fleet"): the credits
/// buy the raid's strength.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RaidFleet {
    pub credits: i32,
    pub soldiers: i32,
    pub fighters: i32,
    pub heavy_cruisers: i32,
}

/// The prompts' suggestions (`5fdf:0307..0457`): a tenth of the money,
/// every unit (a raid needs no generals or carriers).
pub fn raid_defaults(attacker: &Empire) -> RaidFleet {
    RaidFleet {
        credits: attacker.money / 10,
        soldiers: attacker.soldiers,
        fighters: attacker.fighters,
        heavy_cruisers: attacker.heavy_cruisers,
    }
}

/// What a won raid brought home (`5fdf:0d81..1324`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Plunder {
    pub planets: i32,
    pub food: i32,
    pub soldiers: i32,
    pub fighters: i32,
    pub defense_stations: i32,
    pub heavy_cruisers: i32,
    pub carriers: i32,
    pub generals: i32,
    pub agents: i32,
    pub credits: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Raid {
    pub lost_soldiers: i32,
    pub lost_fighters: i32,
    pub lost_heavy_cruisers: i32,
    /// The outcome score (`5fdf:0a49..0cae`): won above 0; the words of
    /// the victory come from it.
    pub score: i32,
    pub plunder: Option<Plunder>,
}

/// A pirate raid (`5fdf:0297`): `fleet` must not exceed what the attacker
/// has. The credits are spent, the battle fought, and a won raid plunders
/// the team, which bears a grudge against the raider from then on.
pub fn raid(attacker: &mut Empire, pirate: &mut Pirate, fleet: RaidFleet, rng: &mut Rng) -> Raid {
    let worth = attacker.net_worth().max(1);
    // The original divides by the net worth unguarded; it is never 0 for
    // an empire that has planets.
    let strength = if i64::from(worth) * 500 < i64::from(fleet.credits) {
        1000
    } else {
        (fleet.credits.saturating_mul(2) / worth).max(200)
    };
    attacker.money = money::debit(attacker.money, fleet.credits);

    // The pools are fixed for the raid; each hit takes 1/80 of one.
    let pool_soldiers = fleet.soldiers.saturating_add(pirate.soldiers);
    let pool_fighters = fleet.fighters.saturating_add(pirate.fighters);
    let pool_heavy = fleet.heavy_cruisers.saturating_add(pirate.heavy_cruisers);
    let (mut soldiers, mut fighters, mut heavy) =
        (fleet.soldiers, fleet.fighters, fleet.heavy_cruisers);
    let hit = |stock: &mut i32, pool: i32| *stock = (*stock - (pool / 80 + 1)).max(0);
    let mut round = 0;
    loop {
        if rng.rnd(1100) < strength && pirate.soldiers > 0 {
            hit(&mut pirate.soldiers, pool_soldiers);
        }
        if rng.rnd(1300) < strength && pirate.heavy_cruisers > 0 {
            hit(&mut pirate.heavy_cruisers, pool_heavy);
        }
        if rng.rnd(1200) < strength && pirate.fighters > 0 {
            hit(&mut pirate.fighters, pool_fighters);
        }
        if rng.rnd(1200) < strength && pirate.defense_stations > 0 {
            let stations = pirate.defense_stations;
            hit(&mut pirate.defense_stations, stations);
        }
        // The pirates hit back.
        if rng.rnd(500) < 80 && soldiers > 0 {
            soldiers -= pool_soldiers / 80 + 1;
        }
        if rng.rnd(500) < 80 && heavy > 0 {
            heavy -= pool_heavy / 80 + 1;
        }
        if rng.rnd(500) < 80 && fighters > 0 {
            fighters -= pool_fighters / 80 + 1;
        }
        round += 1;
        // Stops after the 26th round (the counter is tested after it is
        // raised, `5fdf:08b4`).
        let retreat = soldiers <= fleet.soldiers / 2
            && heavy <= fleet.heavy_cruisers / 2
            && fighters <= fleet.fighters / 2;
        let pirates_beaten =
            pirate.soldiers <= 0 && pirate.heavy_cruisers <= 0 && pirate.fighters <= 0;
        let total = pool_soldiers as i64 + pool_heavy as i64 + pool_fighters as i64;
        let remaining = soldiers as i64 + heavy as i64 + fighters as i64;
        if round > 25 || retreat || pirates_beaten || remaining < total / 5 {
            break;
        }
    }
    let (soldiers, fighters, heavy) = (soldiers.max(0), fighters.max(0), heavy.max(0));
    let lost_soldiers = fleet.soldiers - soldiers;
    let lost_fighters = fleet.fighters - fighters;
    let lost_heavy = fleet.heavy_cruisers - heavy;
    attacker.soldiers -= lost_soldiers;
    attacker.heavy_cruisers -= lost_heavy;
    attacker.fighters -= lost_fighters;

    let score = outcome(pirate, fighters, soldiers, heavy);
    let plunder = (score > 0).then(|| plunder(attacker, pirate, score, rng));
    Raid {
        lost_soldiers,
        lost_fighters,
        lost_heavy_cruisers: lost_heavy,
        score,
        plunder,
    }
}

/// The outcome score (`5fdf:0a49..0cae`), from what is left on each side.
fn outcome(pirate: &Pirate, fighters: i32, soldiers: i32, heavy: i32) -> i32 {
    let sides = [
        (pirate.fighters, fighters),
        (pirate.soldiers, soldiers),
        (pirate.heavy_cruisers, heavy),
    ];
    let mut score = 0;
    for (theirs, ours) in sides {
        score -= i32::from(theirs > 0);
        score += i32::from(ours > 0);
    }
    for (theirs, ours) in sides {
        score -= i32::from(theirs > ours);
        score += i32::from(theirs < ours);
    }
    for (theirs, ours) in sides {
        score -= i32::from(i64::from(ours) * 2 < i64::from(theirs));
        score += i32::from(i64::from(theirs) * 2 < i64::from(ours));
    }
    let power = |f: i32, s: i32, h: i32| i64::from(f) * 2 + i64::from(s) + i64::from(h) * 13;
    if power(pirate.fighters, pirate.soldiers, pirate.heavy_cruisers)
        > power(fighters, soldiers, heavy)
    {
        score - 5
    } else {
        score + 5
    }
}

/// A won raid's plunder (`5fdf:0d81..1600`): every stock divided by `d`,
/// the food and credits whole.
fn plunder(attacker: &mut Empire, pirate: &mut Pirate, score: i32, rng: &mut Rng) -> Plunder {
    // "RaidWar" screen 1 time in 13 (`5fdf:0d8b`); the remake has no
    // screens, but the draw is kept.
    rng.rnd(13);
    let mut d: i32 = 3;
    if attacker.turn < 0 {
        d += 3;
    }
    if attacker.score > 100_000 {
        d += 2;
    }
    if attacker.planets.total() > 500 {
        d += 2;
    }
    if attacker.net_worth() > 100_000 {
        d += 4;
    }
    d -= i32::from(score > 3) + i32::from(score > 6) + i32::from(score > 9);
    let d = d.max(2);

    let mut taken = Plunder::default();
    for t in PlanetType::ALL {
        let take = (pirate.planets[t as usize] / d).clamp(0, 100);
        attacker.planets[t].count = attacker.planets[t].count.saturating_add(take);
        pirate.planets[t as usize] = (pirate.planets[t as usize] - take).max(0);
        taken.planets += take;
    }
    taken.food = pirate.food;
    taken.credits = pirate.credits;
    let take = |theirs: &mut i32, ours: &mut i32| {
        let amount = *theirs / d;
        *ours = ours.saturating_add(amount);
        *theirs = (*theirs - amount).max(0);
        amount
    };
    taken.soldiers = take(&mut pirate.soldiers, &mut attacker.soldiers);
    taken.fighters = take(&mut pirate.fighters, &mut attacker.fighters);
    taken.generals = take(&mut pirate.generals, &mut attacker.generals);
    taken.heavy_cruisers = take(&mut pirate.heavy_cruisers, &mut attacker.heavy_cruisers);
    taken.carriers = take(&mut pirate.carriers, &mut attacker.carriers);
    taken.defense_stations = take(&mut pirate.defense_stations, &mut attacker.defense_stations);
    taken.agents = take(&mut pirate.agents, &mut attacker.agents);
    attacker.food = attacker.food.saturating_add(pirate.food);
    attacker.money = money::credit(attacker.money, pirate.credits);
    pirate.food = 0;
    pirate.credits = 0;
    let grudge = &mut pirate.grudges[attacker.number];
    *grudge = grudge.saturating_add(1);
    taken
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
        let names: std::collections::HashSet<_> = teams
            .iter()
            .map(|p| (p.first_word, p.second_word))
            .collect();
        assert_eq!(names.len(), 9);
        assert!(teams.iter().all(|p| (p.first_word as usize) < FIRST_WORDS));
        assert_eq!(teams[4].net_worth(), 0);
    }

    #[test]
    fn teams_grow_once_per_run_up_to_their_caps() {
        let mut teams = create_teams(0, &mut Rng::new(1, 1));
        let mut rng = Rng::new(2, 2);
        grow_all(&mut teams, 3_599, &mut rng);
        assert_eq!(teams[0].credits, 0, "not an hour yet");
        // Five hours waited, one growth: team 1 earns 10,000, team 9 90,000.
        grow_all(&mut teams, 3_600 * 5, &mut rng);
        assert_eq!(teams[0].last_growth, 3_600 * 5);
        assert_eq!(teams[0].credits, 10_000);
        assert_eq!(teams[8].credits, 90_000);
        assert!(teams[0].soldiers < 100);
        teams[0].planets[PlanetType::Government as usize] = 10;
        teams[0].planets[PlanetType::Supply as usize] = 100;
        let before = teams[0].clone();
        teams[0].grow(&mut rng);
        assert!(teams[0].fighters >= before.fighters + 40, "supply * 4 / 10");
        assert!(teams[0].carriers >= before.carriers + 20, "supply * 2 / 10");
        assert!(teams[0].agents >= before.agents + 20, "government * 2");
        teams[0].soldiers = 3_000;
        teams[0].grow(&mut rng);
        assert_eq!(teams[0].soldiers, 3_000, "at its cap");
    }

    fn armed_team() -> Pirate {
        let mut team = create_teams(0, &mut Rng::new(1, 1)).remove(4);
        team.soldiers = 900;
        team.fighters = 600;
        team.heavy_cruisers = 300;
        team.defense_stations = 160;
        team.carriers = 30;
        team.generals = 40;
        team.agents = 90;
        team.food = 5_000;
        team.credits = 70_000;
        team.planets[PlanetType::Ore as usize] = 90;
        team.planets[PlanetType::Food as usize] = 1_000;
        team
    }

    #[test]
    fn the_outcome_compares_what_is_left() {
        let mut team = armed_team();
        // Nothing left of the pirates, everything of ours: 3 + 3 + 3 + 5.
        team.soldiers = 0;
        team.fighters = 0;
        team.heavy_cruisers = 0;
        assert_eq!(outcome(&team, 10, 10, 10), 14);
        // The reverse.
        let team = armed_team();
        assert_eq!(outcome(&team, 0, 0, 0), -14);
        // Even forces: −3 + 3, no side ahead, and the pirates' power is not
        // above ours: +5.
        assert_eq!(outcome(&team, 600, 900, 300), 5);
    }

    #[test]
    fn a_strong_raid_plunders_the_team() {
        let mut attacker = crate::samples::turn5();
        attacker.number = 3;
        attacker.soldiers = 20_000;
        attacker.fighters = 20_000;
        attacker.heavy_cruisers = 10_000;
        attacker.money = 1_000_000;
        let (money, food, ore) = (
            attacker.money,
            attacker.food,
            attacker.planets[PlanetType::Ore].count,
        );
        let fleet = RaidFleet {
            credits: 100_000,
            ..raid_defaults(&attacker)
        };
        let mut team = armed_team();
        let report = raid(&mut attacker, &mut team, fleet, &mut Rng::new(9, 9));
        let plunder = report.plunder.expect("won");
        assert!(report.score > 9, "a crushing win: {}", report.score);
        // d = 3, + 3 under protection, − 3 for the score above 9; at least 2.
        let d = if attacker.turn < 0 { 3 } else { 2 };
        assert_eq!(plunder.planets, 90 / d + 100);
        assert_eq!(attacker.planets[PlanetType::Ore].count, ore + 90 / d);
        assert_eq!(team.planets[PlanetType::Food as usize], 900);
        assert_eq!((plunder.food, plunder.credits), (5_000, 70_000));
        assert_eq!(attacker.food, food + 5_000);
        assert_eq!(attacker.money, money - 100_000 + 70_000);
        assert_eq!((team.food, team.credits), (0, 0));
        assert_eq!(plunder.generals, 40 / d);
        assert_eq!(team.generals, 40 - 40 / d);
        assert_eq!(team.grudges[3], 1);
        assert_eq!(
            attacker.soldiers,
            20_000 - report.lost_soldiers + plunder.soldiers
        );
    }

    #[test]
    fn a_weak_raid_fails_and_costs_its_losses() {
        let mut attacker = crate::samples::turn5();
        attacker.soldiers = 100;
        attacker.fighters = 0;
        attacker.heavy_cruisers = 0;
        let mut team = armed_team();
        let before = team.clone();
        let fleet = RaidFleet {
            credits: 0,
            ..raid_defaults(&attacker)
        };
        let report = raid(&mut attacker, &mut team, fleet, &mut Rng::new(4, 4));
        assert!(report.plunder.is_none());
        assert!(report.score <= 0);
        assert_eq!(attacker.soldiers, 100 - report.lost_soldiers);
        // 100 soldiers are below a fifth of the pools (1,900 / 5): the raid
        // stops after one round.
        assert!(report.lost_soldiers <= 13);
        assert_eq!(team.food, before.food);
        assert_eq!(team.grudges, before.grudges);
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
        let picks: std::collections::HashSet<_> = (0..50)
            .map(|s| pick_for(&teams, 4, &mut Rng::new(s, 0)))
            .collect();
        assert_eq!(picks, [2, 6].into_iter().collect());
    }
}
