//! Maintenance between sessions (`docs/game/maintenance.md`), run inside
//! the galaxy lock before anything else (`5680:0c52`).
//!
//! So far: planet regeneration, the hourly clock and the per-empire daily
//! update. Not yet: pirate growth (hourly), the news, nuclear and psionic
//! supplies, the lottery, the day's Masters and the interest rate (daily).

use crate::empire::Empire;
use crate::galaxy::Galaxy;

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

/// The hourly maintenance: the hours elapsed since the last run. Each hour
/// will grow the pirates (`4b5f:034a`, not transcribed into the remake yet).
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

/// What a session's maintenance did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MaintenanceReport {
    pub hours: i64,
    pub daily: bool,
    /// The empires erased, by slot, with the reason.
    pub erased: Vec<(usize, Erased)>,
}

/// Everything due at `now`, in the original's order. The erased empires
/// are listed but left in `empires`; the caller removes them from the
/// database and the list.
pub fn run(galaxy: &mut Galaxy, empires: &mut [Empire], now: i64) -> MaintenanceReport {
    // Nothing runs after the end of the game (Galaxy +0x50; "never" in the
    // remake, which has no end date yet).
    regenerate_planets(galaxy, now);
    let mut report = MaintenanceReport {
        hours: run_hourly(galaxy, now),
        ..MaintenanceReport::default()
    };
    if daily_due(galaxy, now) {
        report.daily = true;
        for empire in empires.iter_mut() {
            if let Some(reason) = daily_update(empire, galaxy) {
                report.erased.push((empire.number, reason));
            }
        }
        finish_daily(galaxy, now);
    }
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
        let report = run(&mut g, &mut empires, 1_000 + SECONDS_PER_DAY - 1);
        assert!(!report.daily);
        assert_eq!(empires[0].turns_used, 5);

        let report = run(&mut g, &mut empires, 1_000 + SECONDS_PER_DAY);
        assert!(report.daily);
        assert!(report.erased.is_empty());
        assert_eq!(empires[0].turns_used, 0);
        assert_eq!(empires[0].inactive_days_left, 3);
        assert_eq!(empires[0].treaties[2].days_left, 2);
        assert_eq!(g.last_daily, 1_000 + SECONDS_PER_DAY);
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
}
