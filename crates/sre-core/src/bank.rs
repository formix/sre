//! The Solar Bank (`docs/game/bank.md`): interest (turn step 3), and the
//! bank's menu (turn step 15, also reached from the food market): deposits
//! and repayments, withdrawals and loans. Bonds are in [`crate::bonds`].

use crate::empire::Empire;
use crate::error::RuleError;
use crate::galaxy::Galaxy;
use crate::money::{self, LIMIT};
use crate::planets::PlanetType;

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

fn check(amount: i32, max: i32) -> Result<(), RuleError> {
    if (0..=max).contains(&amount) {
        Ok(())
    } else {
        Err(RuleError::InvalidAmount { max })
    }
}

/// The most the player can deposit ('D', `3e40:0761`): with savings, what
/// keeps the bank under 2,000,000,000; with a loan, any money (paying more
/// than the loan leaves savings).
pub fn deposit_max(empire: &Empire) -> i32 {
    let max = if empire.bank >= 0 {
        empire.money.min(LIMIT - empire.bank)
    } else {
        empire.money
    };
    max.max(0)
}

pub fn deposit(empire: &mut Empire, amount: i32) -> Result<(), RuleError> {
    check(amount, deposit_max(empire))?;
    empire.money -= amount;
    empire.bank += amount;
    Ok(())
}

/// The most the player can withdraw ('W', only with savings, `3e40:09e3`),
/// and whether the 2,000,000,000 cap on money keeps some in the bank
/// ("[SRE can only handle numbers up to ...]").
pub fn withdraw_max(empire: &Empire) -> (i32, bool) {
    if empire.bank <= 0 {
        return (0, false);
    }
    let room = (LIMIT - empire.money).max(0);
    (empire.bank.min(room), empire.bank > room)
}

/// The original moves the money in steps of 10,000,000, then 10,000, to
/// avoid an overflow; the result is the same.
pub fn withdraw(empire: &mut Empire, amount: i32) -> Result<(), RuleError> {
    check(amount, withdraw_max(empire).0)?;
    empire.bank -= amount;
    empire.money += amount;
    Ok(())
}

/// What the bank will lend ('L', only when the balance is 0 or a loan).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoanOffer {
    /// Savings in the bank: no loan ("Take a Loan" is not offered).
    NotOffered,
    /// "Your credit is overdrawn."
    Overdrawn,
    Available {
        max: i32,
        /// "This bank rewards environmentalists who have set up
        /// anti-pollution planets; you have a better credit rating with us."
        environmentalist: bool,
    },
}

/// The credit limit (`3e40:00f0..02d5`), less the current loan.
// RE-CHECK(formula): read from the disassembly, not tested [orig 3e40:0c8a]
pub fn loan_offer(empire: &Empire) -> LoanOffer {
    if empire.bank > 0 {
        return LoanOffer::NotOffered;
    }
    let n = |t: PlanetType| i64::from(empire.planets.count(t));
    let limit: i64 = i64::from(empire.turn) * 35
        + i64::from(empire.soldiers) * 3
        + i64::from(empire.fighters) * 8
        + i64::from(empire.defense_stations) * 10
        + i64::from(empire.heavy_cruisers) * 10
        + i64::from(empire.generals) * 13
        + i64::from(empire.food) / 31
        + 230 * (n(PlanetType::Education) + n(PlanetType::Tourism) + n(PlanetType::Urban))
        + 500 * (n(PlanetType::Ore) + n(PlanetType::Food))
        + 400 * n(PlanetType::Supply)
        + 330 * n(PlanetType::Government)
        + 50 * n(PlanetType::Research)
        + 1100 * n(PlanetType::AntiPollution)
        + 150_000;
    let mut available = limit + i64::from(empire.bank);
    if available <= 0 {
        return LoanOffer::Overdrawn;
    }
    let environmentalist = i64::from(empire.planets.total()) + 8 * n(PlanetType::Petroleum)
        < 100 * n(PlanetType::AntiPollution);
    if environmentalist {
        available += available / 2;
    }
    LoanOffer::Available {
        max: available.min(i64::from(LIMIT)) as i32,
        environmentalist,
    }
}

/// The cost of borrowing `amount` at the galaxy's rate: the finance charge
/// added to the debt, and the yearly payment billed by the expenses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoanTerms {
    pub finance_charge: i32,
    pub yearly_payment: i32,
}

pub fn loan_terms(amount: i32, rate: i16) -> LoanTerms {
    let rate = i32::from(rate);
    LoanTerms {
        finance_charge: amount / 100 * rate,
        yearly_payment: amount / 70 * rate + 1,
    }
}

/// A loan taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Loan {
    /// What the bank lent: less than asked when the money would pass
    /// 2,000,000,000 ("The bank is unable to find the full sum of money for
    /// loan.").
    pub lent: i32,
    pub short: bool,
    pub terms: LoanTerms,
}

/// Borrows `amount`: the money comes in, the debt grows by it and the
/// finance charge, and the yearly payment is added to the bill.
///
/// Remake difference (`docs/original-bugs.md`): the original added no
/// yearly payment for a loan capped at 2,000,000,000; the remake bills
/// what was actually lent.
pub fn take_loan(empire: &mut Empire, galaxy: &Galaxy, amount: i32) -> Result<Loan, RuleError> {
    let max = match loan_offer(empire) {
        LoanOffer::Available { max, .. } => max,
        _ => 0,
    };
    check(amount, max)?;
    let room = (LIMIT - empire.money).max(0);
    let lent = amount.min(room);
    let terms = loan_terms(lent, galaxy.interest_rate);
    empire.bank = money::debit(empire.bank, lent.saturating_add(terms.finance_charge));
    empire.money += lent;
    empire.loan_payment = empire.loan_payment.saturating_add(terms.yearly_payment);
    Ok(Loan {
        lent,
        short: lent < amount,
        terms,
    })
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

    #[test]
    fn deposits_repay_a_loan_and_leave_savings() {
        let mut empire = samples::turn5();
        empire.money = 50_000;
        empire.bank = -20_000;
        assert_eq!(deposit_max(&empire), 50_000);
        deposit(&mut empire, 30_000).unwrap();
        assert_eq!((empire.money, empire.bank), (20_000, 10_000));
        empire.bank = LIMIT - 5;
        assert_eq!(deposit_max(&empire), 5);
        assert_eq!(
            deposit(&mut empire, 6),
            Err(RuleError::InvalidAmount { max: 5 })
        );
    }

    #[test]
    fn withdrawals_keep_money_under_the_cap() {
        let mut empire = samples::turn5();
        empire.bank = 1_000;
        empire.money = 10;
        assert_eq!(withdraw_max(&empire), (1_000, false));
        withdraw(&mut empire, 400).unwrap();
        assert_eq!((empire.money, empire.bank), (410, 600));
        empire.money = LIMIT - 100;
        assert_eq!(withdraw_max(&empire), (100, true));
        empire.bank = -5;
        assert_eq!(withdraw_max(&empire), (0, false));
    }

    #[test]
    fn the_credit_limit_counts_assets() {
        let empire = samples::turn5();
        // -15 × 35 + 118 × 3 + 89 × 8 + 67 × 10 + 8 × 10 + 7 × 13 + 0
        // + 230 × (15 + 97 + 15) + 500 × (29 + 51) + 400 × 20 + 330 + 50 × 15
        // + 150,000
        let limit =
            -525 + 354 + 712 + 670 + 80 + 91 + 230 * 127 + 500 * 80 + 8000 + 330 + 750 + 150_000;
        assert_eq!(
            loan_offer(&empire),
            LoanOffer::Available {
                max: limit,
                environmentalist: false
            }
        );
        let mut indebted = samples::turn5();
        indebted.bank = -limit;
        assert_eq!(loan_offer(&indebted), LoanOffer::Overdrawn);
        indebted.bank = 1;
        assert_eq!(loan_offer(&indebted), LoanOffer::NotOffered);
    }

    #[test]
    fn environmentalists_borrow_half_as_much_again() {
        let mut empire = samples::turn5();
        empire.planets[PlanetType::Petroleum].count = 0;
        empire.planets[PlanetType::AntiPollution].count = 10;
        let LoanOffer::Available {
            max,
            environmentalist,
        } = loan_offer(&empire)
        else {
            panic!("no loan");
        };
        assert!(environmentalist);
        empire.planets[PlanetType::AntiPollution].count = 0;
        let LoanOffer::Available { max: plain, .. } = loan_offer(&empire) else {
            panic!("no loan");
        };
        let with_planets = plain + 11_000;
        assert_eq!(max, with_planets + with_planets / 2);
    }

    #[test]
    fn a_loan_adds_its_charge_and_yearly_payment() {
        let mut empire = samples::turn5();
        empire.money = 1_000;
        let loan = take_loan(&mut empire, &galaxy(), 70_000).unwrap();
        assert_eq!(
            loan.terms,
            LoanTerms {
                finance_charge: 2_100,
                yearly_payment: 3_001
            }
        );
        assert_eq!((empire.money, empire.bank), (71_000, -72_100));
        assert_eq!(empire.loan_payment, 3_001);
        assert!(!loan.short);
    }

    #[test]
    fn a_capped_loan_still_bills_what_was_lent() {
        let mut empire = samples::turn5();
        empire.money = LIMIT - 7_000;
        let loan = take_loan(&mut empire, &galaxy(), 70_000).unwrap();
        assert!(loan.short);
        assert_eq!(loan.lent, 7_000);
        assert_eq!(empire.money, LIMIT);
        assert_eq!(empire.bank, -(7_000 + 210));
        assert_eq!(empire.loan_payment, 7_000 / 70 * 3 + 1);
    }

    #[test]
    fn no_loan_with_savings() {
        let mut empire = samples::turn5();
        empire.bank = 10;
        assert_eq!(
            take_loan(&mut empire, &galaxy(), 1),
            Err(RuleError::InvalidAmount { max: 0 })
        );
    }
}
