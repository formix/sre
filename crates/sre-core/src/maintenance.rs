//! Maintenance between sessions (`docs/game/maintenance.md`), run inside
//! the galaxy lock before anything else (`5680:0c52`).
//!
//! Hourly: planet regeneration, the clock and the pirates' growth. Daily:
//! a new news day and its newspaper, the nuclear and psionic supplies, the
//! per-empire update, the lottery draw, the day's Masters and the interest
//! rate. The backups are made by the program.

use crate::empire::Empire;
use crate::galaxy::Galaxy;
use crate::lottery;
use crate::masters::{self, MastersReport};
use crate::news::{self, News};
use crate::pirate::{self, Pirate};
use crate::rng::Rng;

pub const SECONDS_PER_HOUR: i64 = 3600;
pub const SECONDS_PER_DAY: i64 = 86_400;

/// Days without playing before an empire is erased (resource
/// `InactiveTimeOut`, default 10); playing refills the count.
pub const INACTIVE_TIMEOUT_DAYS: i16 = 10;

/// Regeneration stops while the market holds this many planets.
const PLANETS_MARKET_CAP: i32 = 30_000;

/// One planet joins the market every (setting + 1) seconds (`1c59:0855`,
/// verified in size: 44 → 28,544 over about 32 hours at 3 seconds).
pub fn regenerate_planets(galaxy: &mut Galaxy, now: i64) {
    let seconds = i64::from(galaxy.settings.regeneration_seconds);
    if now <= galaxy.last_regeneration || seconds <= 0 {
        return;
    }
    if galaxy.planets_market >= PLANETS_MARKET_CAP {
        galaxy.last_regeneration = now;
        return;
    }
    let period = seconds + 1;
    let grown = (now - galaxy.last_regeneration) / period;
    if grown > 0 {
        // RE-CHECK(formula): the original adds without capping the result;
        // the remake keeps it in range [orig 1c59:0855]
        galaxy.planets_market =
            (i64::from(galaxy.planets_market) + grown).min(i64::from(i32::MAX)) as i32;
        galaxy.last_regeneration += grown * period;
    }
}

/// The hourly maintenance's clock: the hours elapsed since the last run.
pub fn run_hourly(galaxy: &mut Galaxy, now: i64) -> i64 {
    let mut hours = 0;
    while now - galaxy.last_hourly > SECONDS_PER_HOUR {
        galaxy.last_hourly += SECONDS_PER_HOUR;
        hours += 1;
    }
    hours
}

pub fn daily_due(galaxy: &Galaxy, now: i64) -> bool {
    now - galaxy.last_daily >= i64::from(galaxy.settings.days_per_interval) * SECONDS_PER_DAY
}

/// Why the daily maintenance erases an empire.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Erased {
    /// No planets or no people left ("Player X has collapsed!").
    Collapsed,
    /// Not played for [`INACTIVE_TIMEOUT_DAYS`] ("Empire X erased -
    /// inactive for N days.").
    Inactive,
}

/// The per-empire daily update (`5680:1f8f`): a new day's turns, one
/// inactive day more, one day less on every treaty. Returns why the
/// empire must be erased, if it must.
// RE-CHECK(flow): the erasing follows the default resources
// DeleteDeadPlayers=yes, InactiveTimeOut=10 [orig 5680:1f8f]
pub fn daily_update(empire: &mut Empire, galaxy: &Galaxy) -> Option<Erased> {
    empire.turns_per_interval = galaxy.settings.turns_per_interval;
    empire.turns_used = 0;
    empire.attacks = 0;
    crate::covert::clear_turn_limits(empire);
    empire.inactive_days_left -= 1;
    for treaty in &mut empire.treaties {
        if treaty.days_left > 0 {
            treaty.days_left -= 1;
        }
    }
    if empire.planets.total() == 0 || empire.population == 0 {
        Some(Erased::Collapsed)
    } else if empire.inactive_days_left <= 0 {
        Some(Erased::Inactive)
    } else {
        None
    }
}

/// The end of the daily maintenance.
pub fn finish_daily(galaxy: &mut Galaxy, now: i64) {
    galaxy.last_daily = now;
    galaxy.last_hourly = now;
}

/// The day's change of the bank interest rate (`5680:1de0..1f43`), with
/// the news it makes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RateChange {
    /// +2 below 3 %: "Interest rates go up to N% as the galaxy's economy
    /// booms!"
    Boom,
    /// −3 above 10 %: "Interest rates fall sharply to N% as pirate raids
    /// increase!"
    Raids,
    /// −2, one day in 8: "The galaxy's interest rates fall to N% in response
    /// to a weakening economy."
    Weakening,
    /// −1: "Bank interest rates fall slightly to N%."
    Slightly,
    /// +1: "Bank interest rates rise to N%."
    Rise,
}

/// The daily interest rate change (only in registered games in the
/// original; the remake is always "registered"). The draws come in this
/// order: 1 in 8, then 1 in 5, then 1 in 3.
// RE-CHECK(formula): read from the disassembly, not tested [orig 5680:1de0]
pub fn change_interest_rate(galaxy: &mut Galaxy, rng: &mut Rng) -> Option<RateChange> {
    let rate = galaxy.interest_rate;
    let (change, delta) = if rate < 3 {
        (RateChange::Boom, 2)
    } else if rate > 10 {
        (RateChange::Raids, -3)
    } else if rng.rnd(8) == 0 {
        (RateChange::Weakening, -2)
    } else if rng.rnd(5) == 0 {
        (RateChange::Slightly, -1)
    } else if rng.rnd(3) == 0 {
        (RateChange::Rise, 1)
    } else {
        return None;
    };
    galaxy.interest_rate = rate + delta;
    Some(change)
}

/// The nuclear bomb supply recovers each day (`5680:10ed`, `5680:1124`)
/// and the psionic bomb gets cheaper (`5680:1134`).
// RE-CHECK(formula): read from compact listings, "presumably" in
// maintenance.md [orig 5680:10ed]
pub fn restock_weapons(galaxy: &mut Galaxy) {
    let power = galaxy.nuclear_power;
    galaxy.nuclear_power = power.saturating_add(if power > 400 {
        2
    } else if power > 300 {
        5
    } else {
        15
    });
    if galaxy.nuclear_divisor < 30 {
        galaxy.nuclear_divisor += 1;
    }
    galaxy.psionic_price = (i64::from(galaxy.psionic_price) * 15 / 20).max(5_000_000) as i32;
}

/// What a session's maintenance did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MaintenanceReport {
    pub hours: i64,
    pub daily: bool,
    /// The empires erased, taken out of the list, with the reason.
    pub erased: Vec<(Empire, Erased)>,
    /// The lottery's winner (by slot) and prize.
    pub lottery: Option<(usize, i32)>,
    pub masters: Option<MastersReport>,
    pub interest: Option<RateChange>,
}

/// Everything due at `now`, in the original's order. The erased empires
/// are removed from `empires` and returned in the report; the caller
/// removes them from the database.
pub fn run(
    galaxy: &mut Galaxy,
    empires: &mut Vec<Empire>,
    pirates: &mut [Pirate],
    news: &mut Vec<News>,
    now: i64,
    rng: &mut Rng,
) -> MaintenanceReport {
    // Nothing runs after the end of the game (Galaxy +0x50; "never" in the
    // remake, which has no end date yet).
    regenerate_planets(galaxy, now);
    let mut report = MaintenanceReport {
        hours: run_hourly(galaxy, now),
        ..MaintenanceReport::default()
    };
    if report.hours > 0 {
        // Every hour of the loop asks each team to grow; a team stamps
        // itself on growing, so it grows once (`4b5f:034a`).
        pirate::grow_all(pirates, now, rng);
    }
    if !daily_due(galaxy, now) {
        return report;
    }
    report.daily = true;
    // "Updating news files...", then the day's newspaper (`5680:0160`).
    news::new_day(galaxy, news);
    for item in news::daily_paper(galaxy, empires, rng) {
        news::report(news, galaxy, now, item);
    }
    restock_weapons(galaxy);

    // "Checking top scores and lottery..."
    let mut kept = Vec::with_capacity(empires.len());
    for mut empire in std::mem::take(empires) {
        empire.last_played = empire.last_played.max(galaxy.started);
        match daily_update(&mut empire, galaxy) {
            Some(reason) => report.erased.push((empire, reason)),
            None => kept.push(empire),
        }
    }
    *empires = kept;
    report.lottery = lottery::draw(galaxy, empires, rng);
    report.masters = Some(masters::choose_masters(galaxy, empires));
    report.interest = change_interest_rate(galaxy, rng);
    finish_daily(galaxy, now);
    report
}

/// A player starting to play refills the inactive days (`1e7b:0569`).
pub fn mark_played(empire: &mut Empire, now: i64) {
    empire.last_played = now;
    empire.inactive_days_left = INACTIVE_TIMEOUT_DAYS;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::galaxy::GalaxySettings;
    use crate::planets::PlanetType;
    use crate::samples;
    use crate::treaty::{Treaty, TreatyKind};

    fn galaxy() -> Galaxy {
        Galaxy::new("Test".into(), GalaxySettings::default(), 70_000, 44, 1_000)
    }

    #[test]
    fn planets_regenerate_with_time() {
        let mut g = galaxy();
        // 3-second setting: one planet every 4 seconds.
        regenerate_planets(&mut g, 1_000 + 4 * 100 + 3);
        assert_eq!(g.planets_market, 144);
        assert_eq!(g.last_regeneration, 1_400);
        regenerate_planets(&mut g, 1_401);
        assert_eq!(g.planets_market, 144);
        g.planets_market = 30_000;
        regenerate_planets(&mut g, 5_000);
        assert_eq!((g.planets_market, g.last_regeneration), (30_000, 5_000));
    }

    #[test]
    fn about_32_hours_at_3_seconds_bring_28500_planets() {
        let mut g = galaxy();
        regenerate_planets(&mut g, 1_000 + 114_000);
        assert_eq!(g.planets_market, 44 + 28_500);
    }

    #[test]
    fn hourly_counts_the_hours() {
        let mut g = galaxy();
        assert_eq!(run_hourly(&mut g, 1_000 + 3_600), 0);
        assert_eq!(run_hourly(&mut g, 1_000 + 3 * 3_600 + 1), 3);
        assert_eq!(g.last_hourly, 1_000 + 3 * 3_600);
    }

    #[test]
    fn a_new_day_brings_new_turns() {
        let mut g = galaxy();
        let mut empires = vec![samples::turn5()];
        empires[0].turns_used = 5;
        empires[0].treaties[2] = Treaty {
            days_left: 3,
            kind: TreatyKind::Custom,
            ..Treaty::default()
        };
        let mut pirates = pirate::create_teams(1_000, &mut Rng::new(5, 5));
        let report = run(
            &mut g,
            &mut empires,
            &mut pirates,
            &mut Vec::new(),
            1_000 + SECONDS_PER_DAY - 1,
            &mut Rng::new(1, 1),
        );
        assert!(!report.daily);
        assert_eq!(empires[0].turns_used, 5);
        // 23 hours: each team grew once.
        assert_eq!(pirates[0].credits, 10_000);
        assert_eq!(pirates[0].last_growth, 1_000 + SECONDS_PER_DAY - 1);

        let report = run(
            &mut g,
            &mut empires,
            &mut [],
            &mut Vec::new(),
            1_000 + SECONDS_PER_DAY,
            &mut Rng::new(1, 1),
        );
        assert!(report.daily);
        assert!(report.erased.is_empty());
        assert_eq!(empires[0].turns_used, 0);
        assert_eq!(empires[0].inactive_days_left, 3);
        assert_eq!(empires[0].treaties[2].days_left, 2);
        assert_eq!(g.last_daily, 1_000 + SECONDS_PER_DAY);
    }

    #[test]
    fn a_new_day_brings_the_newspaper() {
        let mut g = galaxy();
        let mut news = vec![News {
            day: 0,
            time: 1_000,
            kind: crate::news::NewsKind::GameReset,
        }];
        run(
            &mut g,
            &mut Vec::new(),
            &mut [],
            &mut news,
            1_000 + SECONDS_PER_DAY,
            &mut Rng::new(1, 1),
        );
        assert_eq!(g.news_day, 1);
        assert_eq!(news[0].day, 0, "yesterday's news is kept");
        assert_eq!(
            news[1].kind,
            crate::news::NewsKind::Masthead(crate::news::Paper::GalacticStar)
        );
        assert_eq!(news[1].day, 1);
    }

    #[test]
    fn dead_and_inactive_empires_are_erased() {
        let g = galaxy();
        let mut dead = samples::turn5();
        dead.population = 0;
        assert_eq!(daily_update(&mut dead, &g), Some(Erased::Collapsed));
        let mut idle = samples::turn5();
        idle.inactive_days_left = 1;
        assert_eq!(daily_update(&mut idle, &g), Some(Erased::Inactive));
        mark_played(&mut idle, 5);
        assert_eq!(daily_update(&mut idle, &g), None);
        assert_eq!(idle.inactive_days_left, INACTIVE_TIMEOUT_DAYS - 1);
    }

    #[test]
    fn planets_are_counted_over_all_types() {
        let g = galaxy();
        let mut empire = samples::turn5();
        for t in PlanetType::ALL {
            empire.planets[t].count = 0;
        }
        assert_eq!(daily_update(&mut empire, &g), Some(Erased::Collapsed));
    }

    #[test]
    fn the_daily_run_erases_draws_and_chooses() {
        let mut g = galaxy();
        let mut alive = samples::turn5();
        alive.score = 20_000;
        alive.lottery_tickets = 2;
        let mut dead = samples::turn5();
        dead.number = 1;
        dead.population = 0;
        dead.lottery_tickets = 5;
        g.lottery_tickets = 7;
        let mut empires = vec![alive, dead];
        let report = run(
            &mut g,
            &mut empires,
            &mut [],
            &mut Vec::new(),
            1_000 + SECONDS_PER_DAY,
            &mut Rng::new(3, 3),
        );
        assert_eq!(report.erased.len(), 1);
        assert_eq!(report.erased[0].0.number, 1);
        assert_eq!(empires.len(), 1);
        // The erased empire's tickets are not drawn: the survivor holds
        // all the remaining ones, and wins unless the draw fell on the
        // erased empire's tickets (7 sold, 2 left in play).
        assert!(report.lottery.is_none_or(|(slot, _)| slot == 0));
        assert_eq!(report.masters.unwrap().solar, masters::Title::New(0));
        assert_eq!(g.solar_master, Some(0));
        assert_eq!(g.nuclear_power, 315);
        assert_eq!(g.psionic_price, 7_500_000);
    }

    #[test]
    fn interest_rates_move() {
        let mut g = galaxy();
        g.interest_rate = 1;
        assert_eq!(
            change_interest_rate(&mut g, &mut Rng::new(0, 0)),
            Some(RateChange::Boom)
        );
        assert_eq!(g.interest_rate, 3);
        g.interest_rate = 12;
        assert_eq!(
            change_interest_rate(&mut g, &mut Rng::new(0, 0)),
            Some(RateChange::Raids)
        );
        assert_eq!(g.interest_rate, 9);
        let mut seen = std::collections::HashSet::new();
        for seed in 0..300 {
            let mut g = galaxy();
            let change = change_interest_rate(&mut g, &mut Rng::new(seed, 0));
            seen.insert(change);
            let expected = match change {
                Some(RateChange::Weakening) => 1,
                Some(RateChange::Slightly) => 2,
                Some(RateChange::Rise) => 4,
                None => 3,
                other => panic!("{other:?}"),
            };
            assert_eq!(g.interest_rate, expected);
        }
        assert_eq!(seen.len(), 4);
    }

    #[test]
    fn weapons_restock_and_psionics_get_cheaper() {
        let mut g = galaxy();
        for (before, after) in [(300, 315), (301, 306), (401, 403)] {
            g.nuclear_power = before;
            restock_weapons(&mut g);
            assert_eq!(g.nuclear_power, after);
        }
        g.nuclear_divisor = 30;
        g.psionic_price = 6_000_000;
        restock_weapons(&mut g);
        assert_eq!((g.nuclear_divisor, g.psionic_price), (30, 5_000_000));
    }
}
