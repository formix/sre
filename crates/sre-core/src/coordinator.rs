//! The Galactic Coordinator's favor (turn step 24) and allowance (session
//! start), `docs/game/civil-war.md`.

use crate::empire::Empire;
use crate::galaxy::Galaxy;
use crate::planets::PlanetType;

/// Turn step 24 (`48cb:2731`): favor drifts toward 0, and enough
/// anti-pollution planets earn one point.
// RE-CHECK(formula): read from the disassembly, not tested [orig 48cb:2731]
pub fn update_favor(empire: &mut Empire) {
    if empire.coordinator_favor < 0 {
        empire.coordinator_favor += 1;
    }
    if empire.coordinator_favor > 0 {
        empire.coordinator_favor -= 2;
    }
    let planets = empire.planets.total();
    if (planets - empire.planets.count(PlanetType::Petroleum)) / 10
        < empire.planets.count(PlanetType::AntiPollution)
    {
        empire.coordinator_favor += 1;
    }
}

/// The allowance paid once per session, before the first turn
/// (`48cb:232d`, verified in issue #9). Returns the credits received
/// ("You receive N credits from the Galactic Coordinator!"), if any.
pub fn pay_allowance(empire: &mut Empire, galaxy: &mut Galaxy) -> Option<i32> {
    if empire.turn < empire.next_allowance {
        return None;
    }
    let divisor = if empire.turn < -25 {
        400
    } else if empire.turn < 1 {
        300
    } else {
        100
    };
    let amount = (galaxy.coordinator_treasury / divisor).max(0);
    empire.money += amount;
    galaxy.coordinator_treasury -= amount;
    empire.next_allowance = empire.turn + galaxy.settings.turns_per_interval;
    Some(amount)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::galaxy::GalaxySettings;
    use crate::samples;

    fn galaxy() -> Galaxy {
        let mut g = Galaxy::new("Test".into(), GalaxySettings::default(), 70_000, 100, 0);
        g.coordinator_treasury = 9980;
        g
    }

    #[test]
    fn a_new_empire_gets_a_third() {
        // Issue #9: turn -20, 9980 / 300 = 33, next allowance -15.
        let mut empire = Empire::new(1, &GalaxySettings::default(), 0);
        let mut g = galaxy();
        assert_eq!(pay_allowance(&mut empire, &mut g), Some(33));
        assert_eq!(empire.money, 10_033);
        assert_eq!(g.coordinator_treasury, 9947);
        assert_eq!(empire.next_allowance, -15);
        // Issue #9: the other empire, at turn -16 with -15 due, gets nothing.
        empire.turn = -16;
        assert_eq!(pay_allowance(&mut empire, &mut g), None);
    }

    #[test]
    fn established_empires_get_more() {
        let mut empire = samples::turn5();
        empire.turn = 3;
        empire.next_allowance = 3;
        let mut g = galaxy();
        assert_eq!(pay_allowance(&mut empire, &mut g), Some(99));
        empire.turn = -30;
        empire.next_allowance = -30;
        assert_eq!(pay_allowance(&mut empire, &mut g), Some(9881 / 400));
    }

    #[test]
    fn favor_drifts_and_anti_pollution_earns_it() {
        let mut empire = samples::turn5();
        empire.coordinator_favor = 10;
        update_favor(&mut empire);
        assert_eq!(empire.coordinator_favor, 8);
        empire.coordinator_favor = -3;
        update_favor(&mut empire);
        assert_eq!(empire.coordinator_favor, -2);
        // (357 + 27 - 114) / 10 = 27, not below 27 anti-pollution planets
        empire.planets[PlanetType::AntiPollution].count = 27;
        empire.coordinator_favor = 0;
        update_favor(&mut empire);
        assert_eq!(empire.coordinator_favor, 0);
        empire.planets[PlanetType::AntiPollution].count = 28;
        update_favor(&mut empire);
        assert_eq!(empire.coordinator_favor, 1);
    }
}
