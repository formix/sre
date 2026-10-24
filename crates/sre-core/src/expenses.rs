//! Expenses, turn step 11, and the army's effectiveness and desertions,
//! turn step 26 (`docs/game/expenses.md`).

use crate::empire::{Empire, Military};
use crate::galaxy::Galaxy;
use crate::money;
use crate::planets::PlanetType;
use crate::rng::Rng;

/// Above this treasury the Coordinator asks no donation and takes no share.
pub const TREASURY_CAP: i32 = 1_500_000_000;

/// `800 × log8(v)` for v = 0..7, as in the table at `5e47:03c6` (v = 1
/// gives 86, not 0; kept).
const LOG8: [i32; 8] = [0, 86, 266, 422, 533, 619, 689, 748];

/// The yearly bill (`5e47:0000`), or what the player pays of it, line by
/// line. Fields are in the order the bill presents them.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Bill {
    /// `+0x10` "Maintaining your planets requires"
    pub planets: i32,
    /// `+0x0C` "For your loan, the bank requires that you pay back"
    pub loan: i32,
    /// `+0x00` "Your military requires"
    pub military: i32,
    /// `+0x08` "Violence within your empire can be reduced by spending"
    pub violence: i32,
    /// `+0x04` "Your Army's effectiveness can be raised by spending"
    pub effectiveness: i32,
    /// `+0x14` "The Galactic Coordinator asks that you donate"
    pub donation: i32,
}

impl Bill {
    pub fn total(&self) -> i32 {
        self.planets
            + self.loan
            + self.military
            + self.violence
            + self.effectiveness
            + self.donation
    }

    /// True when any line is paid less than asked ("Not paying for
    /// maintenance of your empire may lead to DISASTEROUS consequences").
    pub fn underpaid_by(&self, paid: &Bill) -> bool {
        paid.planets < self.planets
            || paid.loan < self.loan
            || paid.military < self.military
            || paid.violence < self.violence
            || paid.effectiveness < self.effectiveness
            || paid.donation < self.donation
    }
}

/// Planet upkeep per planet without inflation: about
/// `800 × log8(planets + 500) − 1400`.
fn planet_cost(planets: i32) -> i32 {
    let mut cost = -1400;
    let mut v = planets + 500;
    while v >= 8 {
        cost += 800;
        v /= 8;
    }
    cost + LOG8[v as usize]
}

/// `5e47:0000`.
pub fn bill(empire: &Empire, galaxy: &Galaxy) -> Bill {
    let planets = empire.planets.total();
    let planets_cost = if galaxy.settings.inflation {
        // Verified (issues #1, #3, #7, #11).
        planets * (i32::from(empire.turn) + 1000)
    } else {
        // RE-CHECK(formula): the cost without inflation is not tested
        // [orig 5e47:0000]
        planets * planet_cost(planets)
    };

    let mut loan = 0;
    if empire.bank < 0 {
        loan = empire.loan_payment;
        if loan + empire.bank > 0 {
            loan = -empire.bank;
        }
    }

    let military = empire.soldiers * 2
        + empire.fighters * 4
        + empire.heavy_cruisers * 12
        + empire.light_cruisers * 10
        + empire.defense_stations * 5;

    let violence = (planets + empire.population * 2) * ((i32::from(empire.violence) + 1) / 2);

    // Verified (issue #11): the division by 100 comes first.
    let upkeep = (empire.fighters * 30
        + empire.soldiers * 15
        + empire.generals * 75
        + empire.heavy_cruisers * 50
        + empire.light_cruisers * 30)
        / 10
        + 17;
    let gap = (100 - i32::from(empire.army_effectiveness)).min(20);

    let donation = if galaxy.coordinator_treasury > TREASURY_CAP {
        0
    } else {
        empire.taxable_income * i32::from(galaxy.settings.galactic_tax_rate)
    };

    Bill {
        planets: planets_cost.max(0),
        loan,
        military,
        violence,
        effectiveness: upkeep / 100 * gap,
        donation,
    }
}

/// "Pay everything automatically": each line in the bill's order, as far
/// as the money goes.
// RE-CHECK(flow): what the original pays automatically when the money does
// not cover the whole bill [orig 5e47:0b9f]
pub fn automatic_payment(bill: &Bill, money: i32) -> Bill {
    let mut left = money.max(0);
    let mut take = |amount: i32| {
        let paid = amount.clamp(0, left);
        left -= paid;
        paid
    };
    Bill {
        planets: take(bill.planets),
        loan: take(bill.loan),
        military: take(bill.military),
        violence: take(bill.violence),
        effectiveness: take(bill.effectiveness),
        donation: take(bill.donation),
    }
}

/// Takes the payment from the money and applies its effects (`5e47:03f6`).
/// The consequences of a shortfall land in later turn steps.
pub fn pay(empire: &mut Empire, galaxy: &mut Galaxy, bill: &Bill, paid: &Bill, rng: &mut Rng) {
    empire.money = money::debit(empire.money, paid.total());
    let effectiveness = i32::from(empire.army_effectiveness);

    if paid.military < bill.military {
        let short = (paid.military - bill.military) / (bill.military / 100 + 1);
        let state = &mut empire.turn_state;
        state.effectiveness_change = short.max(i32::from(i8::MIN)) as i8;
        state.effectiveness_after_pay =
            (effectiveness + short).clamp(i32::from(i8::MIN), i32::from(i8::MAX)) as i8;
        state.army_shortfall = true;
    }

    // Verified (issue #11): 150 credits at 15 per point raised it by 10.
    let mut per_point = bill.effectiveness;
    if effectiveness < 100 {
        per_point /= (100 - effectiveness).min(20);
    }
    let mut left = paid.effectiveness.min(bill.effectiveness * 3 / 2);
    while per_point > 0 && left >= per_point {
        empire.army_effectiveness = (empire.army_effectiveness + 1).clamp(0, 100);
        left -= per_point;
    }

    if paid.violence >= bill.violence - bill.violence / 10 && empire.violence > 0 {
        empire.violence -= 1;
    }

    empire.bank = money::credit(empire.bank, paid.loan);
    if empire.bank >= 0 {
        empire.loan_payment = 0;
    }

    if paid.planets < bill.planets {
        plan_civil_war(empire, bill.planets, paid.planets, rng);
    }

    if paid.donation > bill.donation {
        let mut extra = (paid.donation - bill.donation) / (empire.taxable_income + 1);
        if extra > 1000 {
            extra -= 1000; // as in the original
        }
        if extra > 0 {
            // The original adds it as a 16-bit int [orig 5e47:03f6]
            empire.coordinator_favor += i32::from(extra as i16);
        }
    }
    galaxy.coordinator_treasury += paid.donation / 1000;

    let planets = empire.planets.total();
    if planets > 0 && empire.taxable_income < 2_000_000 {
        empire.efficiency = (empire.taxable_income * 1000 - bill.total()) / planets;
    }
}

/// Unpaid planets plan a civil war, carried out at turn step 25.
// RE-CHECK(formula): read from the disassembly, not tested [orig 5e47:03f6]
fn plan_civil_war(empire: &mut Empire, bill: i32, paid: i32, rng: &mut Rng) {
    let short = (bill - paid) / (bill / 1000 + 1); // per mille
    let planets = empire.planets.total();
    let size = (planets - 3 * empire.planets.count(PlanetType::Government)) * short / 2000;
    if size <= 0 {
        return;
    }
    let ratio = (planets / size).clamp(1, 10_000);
    let mut plan = [0; PlanetType::COUNT];
    let mut total = 0;
    for (i, (_, group)) in empire.planets.iter().enumerate() {
        plan[i] = group.count / ratio;
        total += plan[i];
    }
    for _ in 0..100 {
        if total >= size {
            break;
        }
        let i = rng.rnd(PlanetType::COUNT as i32) as usize;
        if empire.planets.count(PlanetType::ALL[i]) > plan[i] {
            plan[i] += 1;
            total += 1;
        }
    }
    empire.turn_state.planned_civil_war = true;
    empire.turn_state.civil_war_plan = plan;
}

/// Turn step 26 (`44e1:0000`): the effectiveness change, or desertions
/// when the military was underpaid. Returns the units lost.
pub fn army_consequences(empire: &mut Empire) -> Military {
    let state = &empire.turn_state;
    if state.effectiveness_after_pay >= 0 {
        // Verified (issues #2, #10, #11).
        empire.army_effectiveness = (i32::from(empire.army_effectiveness)
            + i32::from(state.effectiveness_change))
        .clamp(0, 100) as i8;
        return Military::default();
    }
    empire.army_effectiveness = 0;
    if !state.army_shortfall {
        return Military::default();
    }
    // RE-CHECK(formula): desertions are read from the code, not tested
    // [orig 44e1:0000]
    let percent = (-i32::from(state.effectiveness_after_pay)).clamp(0, 20);
    empire.lose_military(percent)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::galaxy::GalaxySettings;
    use crate::samples;

    fn galaxy() -> Galaxy {
        Galaxy::new("Test".into(), GalaxySettings::default(), 70_000, 100, 0)
    }

    /// The second empire of issue #11 (1st run): 81 % effectiveness.
    fn issue11() -> Empire {
        let mut empire = samples::turn5();
        empire.soldiers = 148;
        empire.fighters = 108;
        empire.generals = 8;
        empire.heavy_cruisers = 10;
        empire.light_cruisers = 14;
        empire.army_effectiveness = 81;
        empire
    }

    #[test]
    fn planets_cost_turn_plus_1000_with_inflation() {
        let mut empire = samples::turn5();
        empire.turn = -18;
        empire.planets[PlanetType::Supply].count -= 357 - 61;
        assert_eq!(bill(&empire, &galaxy()).planets, 61 * 982);
    }

    #[test]
    fn planets_cost_a_logarithm_without_inflation() {
        assert_eq!(planet_cost(0), -1400 + 2 * 800 + LOG8[7]); // 500 = 7 × 64 + ...
        assert_eq!(planet_cost(12), -1400 + 3 * 800 + LOG8[1]); // 512 = 8^3
        let mut g = galaxy();
        g.settings.inflation = false;
        let empire = samples::turn5();
        assert_eq!(bill(&empire, &g).planets, 357 * planet_cost(357));
    }

    #[test]
    fn effectiveness_line_divides_first() {
        // (108×30 + 148×15 + 8×75 + 10×50 + 14×30) / 10 + 17 = 715; 715 / 100 × 19
        assert_eq!(bill(&issue11(), &galaxy()).effectiveness, 133);
    }

    #[test]
    fn military_violence_and_donation_lines() {
        let mut empire = samples::turn5();
        empire.violence = 3;
        let b = bill(&empire, &galaxy());
        assert_eq!(b.military, 118 * 2 + 89 * 4 + 8 * 12 + 41 * 10 + 67 * 5);
        assert_eq!(b.violence, (357 + 1019 * 2) * 2);
        assert_eq!(b.donation, 625 * 15);
        let mut rich = galaxy();
        rich.coordinator_treasury = TREASURY_CAP + 1;
        assert_eq!(bill(&empire, &rich).donation, 0);
    }

    #[test]
    fn loan_line_is_capped_by_the_debt() {
        let mut empire = samples::turn5();
        empire.bank = -1000;
        empire.loan_payment = 5000;
        assert_eq!(bill(&empire, &galaxy()).loan, 1000);
        empire.bank = -10_000;
        assert_eq!(bill(&empire, &galaxy()).loan, 5000);
    }

    #[test]
    fn a_full_payment_raises_effectiveness_to_100() {
        let mut empire = issue11();
        empire.money = 1_000_000;
        let mut g = galaxy();
        let b = bill(&empire, &g);
        pay(&mut empire, &mut g, &b, &b, &mut Rng::new(0, 0));
        assert_eq!(empire.army_effectiveness, 100);
        assert_eq!(empire.money, 1_000_000 - b.total());
        assert!(!empire.turn_state.army_shortfall);
    }

    #[test]
    fn half_the_effectiveness_line_buys_half_the_gap() {
        // Issue #11 (2nd run): upkeep 1541, gap 20, bill 300; 150 paid at 15
        // per point gives +10.
        let mut empire = samples::turn5();
        empire.soldiers = 313;
        empire.fighters = 226;
        empire.generals = 18;
        empire.heavy_cruisers = 22;
        empire.light_cruisers = 44;
        empire.army_effectiveness = 78;
        empire.money = 10_000_000;
        let mut g = galaxy();
        let b = bill(&empire, &g);
        assert_eq!(b.effectiveness, 300);
        let paid = Bill {
            effectiveness: 150,
            ..b
        };
        pay(&mut empire, &mut g, &b, &paid, &mut Rng::new(0, 0));
        assert_eq!(empire.army_effectiveness, 88);
    }

    #[test]
    fn an_unpaid_military_brings_desertions() {
        let mut empire = samples::turn5();
        empire.money = 1_000_000;
        let mut g = galaxy();
        let b = bill(&empire, &g);
        let paid = Bill { military: 0, ..b };
        pay(&mut empire, &mut g, &b, &paid, &mut Rng::new(0, 0));
        // -(1433 / (1433 / 100 + 1)) = -95
        assert_eq!(empire.turn_state.effectiveness_change, -95);
        assert_eq!(empire.turn_state.effectiveness_after_pay, 5);
        assert!(empire.turn_state.army_shortfall);

        let mut broke = empire.clone();
        broke.army_effectiveness = 50;
        broke.turn_state.effectiveness_after_pay = -45;
        let lost = army_consequences(&mut broke);
        assert_eq!(broke.army_effectiveness, 0);
        assert_eq!(lost.soldiers, 118 * 20 / 100);
        assert_eq!(broke.soldiers, 118 - 23);

        let lost = army_consequences(&mut empire);
        assert_eq!(empire.army_effectiveness, 5);
        assert_eq!(lost, Military::default());
    }

    #[test]
    fn a_paid_but_hungry_army_loses_effectiveness_only() {
        // Issue #2: -19, 100 -> 81, no desertions.
        let mut empire = samples::turn5();
        empire.turn_state.effectiveness_change = -19;
        empire.turn_state.army_shortfall = true;
        let lost = army_consequences(&mut empire);
        assert_eq!(empire.army_effectiveness, 81);
        assert_eq!(lost, Military::default());
    }

    #[test]
    fn paying_the_violence_line_calms_the_empire() {
        let mut empire = samples::turn5();
        empire.violence = 2;
        empire.money = 10_000_000;
        let mut g = galaxy();
        let b = bill(&empire, &g);
        let paid = Bill {
            violence: b.violence - b.violence / 10,
            ..b
        };
        pay(&mut empire, &mut g, &b, &paid, &mut Rng::new(0, 0));
        assert_eq!(empire.violence, 1);
    }

    #[test]
    fn unpaid_planets_plan_a_civil_war() {
        let mut empire = samples::turn5();
        empire.money = 10_000_000;
        let mut g = galaxy();
        let b = bill(&empire, &g);
        let paid = Bill { planets: 0, ..b };
        pay(&mut empire, &mut g, &b, &paid, &mut Rng::new(3, 3));
        let state = &empire.turn_state;
        assert!(state.planned_civil_war);
        // short = 1000 × bill / (bill + 1000) rounded: 998 per mille
        let short = b.planets / (b.planets / 1000 + 1);
        let size = (357 - 3) * short / 2000;
        assert_eq!(state.civil_war_plan.iter().sum::<i32>(), size);
        for (i, t) in PlanetType::ALL.iter().enumerate() {
            assert!(state.civil_war_plan[i] <= empire.planets.count(*t));
        }
    }

    #[test]
    fn donations_go_to_the_treasury_and_extra_buys_favor() {
        let mut empire = samples::turn5();
        empire.money = 10_000_000;
        let mut g = galaxy();
        let b = bill(&empire, &g);
        let paid = Bill {
            donation: b.donation + 626 * 50,
            ..b
        };
        pay(&mut empire, &mut g, &b, &paid, &mut Rng::new(0, 0));
        assert_eq!(empire.coordinator_favor, 50);
        assert_eq!(g.coordinator_treasury, 10_000 + paid.donation / 1000);
    }

    #[test]
    fn efficiency_is_income_per_planet_after_the_bill() {
        let mut empire = samples::turn5();
        empire.money = 10_000_000;
        let mut g = galaxy();
        let b = bill(&empire, &g);
        pay(&mut empire, &mut g, &b, &b, &mut Rng::new(0, 0));
        assert_eq!(empire.efficiency, (625 * 1000 - b.total()) / 357);
    }

    #[test]
    fn automatic_payment_stops_when_the_money_runs_out() {
        let b = Bill {
            planets: 100,
            loan: 50,
            military: 80,
            violence: 10,
            effectiveness: 5,
            donation: 7,
        };
        let paid = automatic_payment(&b, 200);
        assert_eq!(
            paid,
            Bill {
                planets: 100,
                loan: 50,
                military: 50,
                violence: 0,
                effectiveness: 0,
                donation: 0,
            }
        );
        assert_eq!(automatic_payment(&b, 1000), b);
        assert!(b.underpaid_by(&paid));
        assert!(!b.underpaid_by(&b));
    }
}
