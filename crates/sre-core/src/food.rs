//! The food market and feeding, turn step 12 (`docs/game/food.md`).

use crate::empire::Empire;
use crate::error::RuleError;
use crate::expenses::TREASURY_CAP;
use crate::galaxy::Galaxy;
use crate::money;

/// Food needed this turn (`512e:0105`, verified in issues #2, #3, #9).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FoodNeeds {
    pub people: i32,
    pub army: i32,
}

pub fn needs(empire: &Empire) -> FoodNeeds {
    FoodNeeds {
        people: empire.population * 38 / 100,
        army: empire.soldiers * 3 / 100,
    }
}

/// Price per megaton for a market holding `market + quantity` megatons
/// (`512e:0000`, verified in issues #3, #9).
pub fn price(market: i32, quantity: i32) -> i32 {
    let total = (market + quantity).max(0);
    if total < 160_000 {
        85 - total / 2000
    } else {
        5
    }
}

/// How the market describes the demand (`512e:0072`), by price.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Demand {
    /// price < 10, "very low" (`DS:3be1`)
    VeryLow,
    /// < 20, "low" (`DS:3bea`)
    Low,
    /// < 40, "moderate" (`DS:3bee`)
    Moderate,
    /// < 60, "medium" (`DS:3bf7`)
    Medium,
    /// < 80, "high" (`DS:3bfe`)
    High,
    /// "great" (`DS:3c03`)
    Great,
}

// The six words are consecutive in SRE.EXE: "very low", "low", "moderate",
// "medium", "high", "great" (DS:3be1..3c03).
pub fn demand(price: i32) -> Demand {
    match price {
        ..10 => Demand::VeryLow,
        10..20 => Demand::Low,
        20..40 => Demand::Moderate,
        40..60 => Demand::Medium,
        60..80 => Demand::High,
        _ => Demand::Great,
    }
}

/// The prices shown when the market opens; they do not change while it
/// stays open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Prices {
    pub buy: i32,
    pub sell: i32,
}

/// Your own surplus moves the price (verified, issue #3); the sell price
/// is half the buy price (verified, issue #9).
pub fn prices(empire: &Empire, galaxy: &Galaxy) -> Prices {
    let need = needs(empire);
    let surplus = empire.food - need.people - need.army;
    let buy = price(galaxy.food_market, surplus);
    Prices { buy, sell: buy / 2 }
}

/// Most megatons the empire can buy.
pub fn max_purchase(empire: &Empire, galaxy: &Galaxy, prices: &Prices) -> i32 {
    if prices.buy <= 0 {
        return 0;
    }
    (empire.money / prices.buy).min(galaxy.food_market).max(0)
}

/// The amount the buy prompt suggests: the shortfall, clamped to the
/// maximum.
pub fn suggested_purchase(empire: &Empire, galaxy: &Galaxy, prices: &Prices) -> i32 {
    let need = needs(empire);
    let shortfall = need.people + need.army - empire.food;
    shortfall.clamp(0, max_purchase(empire, galaxy, prices))
}

/// Verified (issue #3): money, market, food and the Coordinator's share.
pub fn buy(
    empire: &mut Empire,
    galaxy: &mut Galaxy,
    prices: &Prices,
    amount: i32,
) -> Result<(), RuleError> {
    let max = max_purchase(empire, galaxy, prices);
    if !(0..=max).contains(&amount) {
        return Err(RuleError::InvalidAmount { max });
    }
    let cost = amount * prices.buy;
    empire.money = money::debit(empire.money, cost);
    if galaxy.coordinator_treasury < TREASURY_CAP {
        galaxy.coordinator_treasury += cost / 1000;
    }
    empire.food += amount;
    galaxy.food_market -= amount;
    Ok(())
}

/// Verified (issue #9): price, money, market and food.
pub fn sell(
    empire: &mut Empire,
    galaxy: &mut Galaxy,
    prices: &Prices,
    amount: i32,
) -> Result<(), RuleError> {
    let max = empire.food.max(0);
    if !(0..=max).contains(&amount) {
        return Err(RuleError::InvalidAmount { max });
    }
    let proceeds = amount * prices.sell;
    empire.money = money::credit(empire.money, proceeds);
    // RE-CHECK(formula): the treasury's share of a sale was not observed
    // (sales under 1000 credits move it by 0) [orig 512e:018b]
    galaxy.coordinator_treasury = (galaxy.coordinator_treasury - proceeds / 1000).max(0);
    empire.food -= amount;
    galaxy.food_market += amount;
    Ok(())
}

/// The shortfalls of a feeding, also recorded in the turn state for the
/// civil war and army steps.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Feeding {
    pub fed_people: i32,
    pub fed_army: i32,
    /// People left hungry (insurgent strength, `+0x223`); 0 when fed.
    pub insurgent_strength: i32,
    /// The army's effectiveness change from hunger, -39..0.
    pub effectiveness_change: i8,
}

/// Gives food to the people, then to the army, each capped by its need and
/// by the stock (`512e:0c2a..0e16`, verified in issues #1, #2, #10, #11).
pub fn feed(empire: &mut Empire, to_people: i32, to_army: i32) -> Feeding {
    let need = needs(empire);
    let fed_people = to_people.clamp(0, need.people.min(empire.food).max(0));
    empire.food -= fed_people;
    let fed_army = to_army.clamp(0, need.army.min(empire.food).max(0));
    empire.food -= fed_army;

    let mut result = Feeding {
        fed_people,
        fed_army,
        ..Feeding::default()
    };
    let state = &mut empire.turn_state;
    if fed_people < need.people {
        result.insurgent_strength =
            (empire.population * (need.people - fed_people) / need.people).max(0);
        state.insurgents = true;
        // Overwritten, not added to: only this turn's shortfall counts.
        state.insurgent_strength = result.insurgent_strength;
    }
    if fed_army < need.army {
        result.effectiveness_change = (-(39 * (need.army - fed_army) / need.army)) as i8;
        state.effectiveness_change = state.effectiveness_change.min(result.effectiveness_change);
        state.army_shortfall = true;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::galaxy::GalaxySettings;
    use crate::samples;

    fn galaxy(food_market: i32) -> Galaxy {
        Galaxy::new(
            "Test".into(),
            GalaxySettings::default(),
            food_market,
            100,
            0,
        )
    }

    /// The empire of issue #3, after production: 304 M people, 46
    /// soldiers, 2495 megatons.
    fn issue3() -> Empire {
        let mut empire = samples::turn5();
        empire.population = 304;
        empire.soldiers = 46;
        empire.food = 48 + 2447;
        empire.money = 124_763;
        empire
    }

    #[test]
    fn needs_and_buying_match_issue_3() {
        let mut empire = issue3();
        let mut g = galaxy(70_000);
        g.coordinator_treasury = 9973;
        assert_eq!(
            needs(&empire),
            FoodNeeds {
                people: 115,
                army: 1
            }
        );
        let p = prices(&empire, &g);
        // 85 - (70000 + 2379) / 2000
        assert_eq!(p, Prices { buy: 49, sell: 24 });
        assert_eq!(max_purchase(&empire, &g, &p), 2546);
        buy(&mut empire, &mut g, &p, 50).unwrap();
        assert_eq!(empire.money, 124_763 - 2450);
        assert_eq!(g.food_market, 69_950);
        assert_eq!(g.coordinator_treasury, 9975);
        feed(&mut empire, 115, 1);
        assert_eq!(empire.food, 2429);
    }

    #[test]
    fn selling_matches_issue_9() {
        let mut empire = samples::turn5();
        empire.population = 120;
        empire.soldiers = 39;
        empire.food = 2326;
        empire.money = 0;
        let mut g = galaxy(69_930);
        let p = prices(&empire, &g);
        assert_eq!(p, Prices { buy: 49, sell: 24 });
        sell(&mut empire, &mut g, &p, 20).unwrap();
        assert_eq!(empire.money, 480);
        assert_eq!(g.food_market, 69_950);
        assert_eq!(empire.food, 2306);
    }

    #[test]
    fn amounts_out_of_range_are_refused() {
        let mut empire = issue3();
        let mut g = galaxy(70_000);
        let p = prices(&empire, &g);
        assert_eq!(
            buy(&mut empire, &mut g, &p, 2547),
            Err(RuleError::InvalidAmount { max: 2546 })
        );
        assert_eq!(
            sell(&mut empire, &mut g, &p, 2496),
            Err(RuleError::InvalidAmount { max: 2495 })
        );
        assert_eq!(
            buy(&mut empire, &mut g, &p, -1),
            Err(RuleError::InvalidAmount { max: 2546 })
        );
        assert_eq!(empire, issue3());
    }

    #[test]
    fn a_large_market_sells_cheap() {
        assert_eq!(price(159_999, 0), 6);
        assert_eq!(price(160_000, 0), 5);
        assert_eq!(price(0, -500), 85);
        assert_eq!(demand(price(158_000, 0)), Demand::VeryLow);
        assert_eq!(demand(85), Demand::Great);
        assert_eq!(demand(49), Demand::Medium);
    }

    #[test]
    fn the_suggestion_is_the_shortfall() {
        let mut empire = issue3();
        empire.food = 100;
        let g = galaxy(70_000);
        let p = prices(&empire, &g);
        assert_eq!(suggested_purchase(&empire, &g, &p), 16);
        empire.food = 5000;
        assert_eq!(suggested_purchase(&empire, &g, &p), 0);
    }

    #[test]
    fn hungry_people_become_insurgents() {
        // Issue #1: 54 of 60 megatons for 159 M people -> 15.
        let mut empire = samples::turn5();
        empire.population = 159;
        empire.soldiers = 0;
        empire.food = 1000;
        let result = feed(&mut empire, 54, 0);
        assert_eq!(result.insurgent_strength, 15);
        assert!(empire.turn_state.insurgents);
        assert_eq!(empire.turn_state.insurgent_strength, 15);
        assert!(!empire.turn_state.army_shortfall);
    }

    #[test]
    fn a_hungry_army_loses_effectiveness() {
        // Issue #2: 1 of 2 megatons -> -19; issue #11: 3 of 7 -> -22.
        let mut empire = samples::turn5();
        empire.food = 10_000;
        empire.soldiers = 78;
        let need = needs(&empire);
        let result = feed(&mut empire, need.people, 1);
        assert_eq!(result.effectiveness_change, -19);
        assert!(empire.turn_state.army_shortfall);

        let mut empire = samples::turn5();
        empire.food = 10_000;
        empire.soldiers = 236;
        let need = needs(&empire);
        feed(&mut empire, need.people, 3);
        assert_eq!(empire.turn_state.effectiveness_change, -22);
    }

    #[test]
    fn feeding_is_capped_by_need_and_stock() {
        let mut empire = samples::turn5();
        empire.food = 300;
        let result = feed(&mut empire, 10_000, 10_000);
        // need 387 people, 3 army: all 300 go to the people
        assert_eq!((result.fed_people, result.fed_army), (300, 0));
        assert_eq!(empire.food, 0);
        assert_eq!(result.effectiveness_change, -39);
    }
}
