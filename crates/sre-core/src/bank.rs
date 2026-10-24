//! The Solar Bank (`docs/game/bank.md`). So far: the interest of turn step 3.

use crate::empire::Empire;
use crate::galaxy::Galaxy;

/// Turn step 3 (`48cb:2598`): a loan grows by the rate each turn, savings
/// by a fifth of it.
// RE-CHECK(formula): read from the disassembly, not tested [orig 48cb:2598]
pub fn add_interest(empire: &mut Empire, galaxy: &Galaxy) {
    let rate = i32::from(galaxy.interest_rate);
    if (-500_000_000..0).contains(&empire.bank) {
        empire.bank += empire.bank / 100 * rate;
    }
    if (1..=1_000_000_000).contains(&empire.bank) {
        empire.bank += empire.bank / 500 * rate;
    }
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
    fn savings_earn_a_fifth_of_the_rate() {
        let mut empire = samples::turn5();
        empire.bank = 100_000;
        add_interest(&mut empire, &galaxy());
        assert_eq!(empire.bank, 100_600);
    }

    #[test]
    fn loans_grow_by_the_rate() {
        let mut empire = samples::turn5();
        empire.bank = -100_000;
        add_interest(&mut empire, &galaxy());
        assert_eq!(empire.bank, -103_000);
    }

    #[test]
    fn large_balances_earn_nothing() {
        let mut empire = samples::turn5();
        for balance in [0, 1_000_000_001, -500_000_001] {
            empire.bank = balance;
            add_interest(&mut empire, &galaxy());
            assert_eq!(empire.bank, balance);
        }
    }
}
