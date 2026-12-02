//! Government Spending, turn step 16 (`docs/game/buysell.md`).

use crate::empire::Empire;
use crate::error::RuleError;
use crate::galaxy::Galaxy;
use crate::money;
use crate::planets::PlanetType;

/// The items of the spending screen, in its order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Item {
    Soldiers,
    Fighters,
    DefenseStations,
    Generals,
    CommandShip,
    /// "Colonize planets": one price for every type.
    Planets,
    Agents,
    HeavyCruisers,
    Carriers,
}

impl Item {
    pub const ALL: [Item; 9] = [
        Item::Soldiers,
        Item::Fighters,
        Item::DefenseStations,
        Item::Generals,
        Item::CommandShip,
        Item::Planets,
        Item::Agents,
        Item::HeavyCruisers,
        Item::Carriers,
    ];

    /// What the Selling screen offers; planets are released instead
    /// ([`release_planets`]).
    pub const SELLABLE: [Item; 7] = [
        Item::Soldiers,
        Item::Fighters,
        Item::DefenseStations,
        Item::Generals,
        Item::Agents,
        Item::HeavyCruisers,
        Item::Carriers,
    ];

    pub fn sellable(self) -> bool {
        !matches!(self, Item::CommandShip | Item::Planets)
    }
}

/// A government planet holds 300 places; a general takes 6, an agent 1.
const GOVERNMENT_PLACES: i32 = 300;
const GENERAL_PLACES: i32 = 6;

/// Price without inflation (read from the code, not tested).
fn stable_price(item: Item, e: &Empire, nw: i32) -> i32 {
    match item {
        Item::Soldiers => 180 + nw / 1000,
        Item::Fighters => 240 + nw / 800,
        Item::DefenseStations => 320 + nw / 700,
        Item::Generals => 670 + nw / 300,
        Item::CommandShip => 8800 + nw / 100,
        Item::Planets => 13_000 + e.planets.total() + nw / 100,
        Item::Agents => 4300 + nw / 200,
        Item::HeavyCruisers => 1100 + nw / 600,
        Item::Carriers => 850 + nw / 700,
    }
}

/// Price with inflation (verified on the screens of issues #7, #9, #10).
fn inflated_price(item: Item, e: &Empire, nw: i32) -> i32 {
    let turn = i32::from(e.turn);
    let planets = e.planets.total();
    match item {
        Item::Soldiers => 180 + 2 * turn + e.soldiers / 1800 + e.fighters / 12_400 + nw / 5000,
        Item::Fighters => 240 + 5 * turn / 2 + e.soldiers / 7000 + e.fighters / 1690 + nw / 400,
        Item::DefenseStations => {
            320 + 3 * turn
                + e.soldiers / 7500
                + e.fighters / 9000
                + e.defense_stations / 1460
                + nw / 300
        }
        Item::Generals => 670 + 14 * turn + e.soldiers / 1790 + e.generals / 170 + planets / 10,
        Item::CommandShip => 5000 + e.soldiers / 850 + e.fighters / 950,
        Item::Planets => {
            let divisor = if turn < 0 {
                3
            } else if planets < 300 {
                2
            } else {
                1
            };
            ((planets + e.score / 2 + nw / 10 + turn.max(0)) * 97 + 50_000) / divisor / 10
        }
        Item::Agents => 2218 + 18 * turn + e.agents + 7 * planets + e.score / 10,
        Item::HeavyCruisers => {
            1100 + 7 * turn + e.fighters / 1220 + planets / 5 + e.defense_stations / 2500 + nw / 150
        }
        Item::Carriers => 850 + 7 * turn + planets / 10 + nw / 100,
    }
}

/// The buy price of one unit (`1af6:0006..0624`), with the net worth the
/// screen computed.
fn price_with(item: Item, empire: &Empire, galaxy: &Galaxy, net_worth: i32) -> i32 {
    if galaxy.settings.inflation {
        inflated_price(item, empire, net_worth)
    } else {
        // RE-CHECK(formula): the prices without inflation are read from the
        // code, not tested [orig 1af6:0006]
        stable_price(item, empire, net_worth)
    }
}

/// The buy price of one unit now.
pub fn buy_price(item: Item, empire: &Empire, galaxy: &Galaxy) -> i32 {
    price_with(item, empire, galaxy, empire.net_worth())
}

/// The sell price: a third of the buy price, for every item (`1af6:08f1`).
// RE-CHECK(formula): read from the code, no sale observed yet [orig 1af6:08f1]
pub fn sell_price(item: Item, empire: &Empire, galaxy: &Galaxy) -> i32 {
    buy_price(item, empire, galaxy) / 3
}

/// How many the empire owns (the command ship: % completed).
pub fn owned(item: Item, e: &Empire) -> i32 {
    match item {
        Item::Soldiers => e.soldiers,
        Item::Fighters => e.fighters,
        Item::DefenseStations => e.defense_stations,
        Item::Generals => e.generals,
        Item::CommandShip => i32::from(e.command_ship),
        Item::Planets => e.planets.total(),
        Item::Agents => e.agents,
        Item::HeavyCruisers => e.heavy_cruisers,
        Item::Carriers => e.carriers,
    }
}

fn units(item: Item, e: &mut Empire) -> Option<&mut i32> {
    match item {
        Item::Soldiers => Some(&mut e.soldiers),
        Item::Fighters => Some(&mut e.fighters),
        Item::DefenseStations => Some(&mut e.defense_stations),
        Item::Generals => Some(&mut e.generals),
        Item::Agents => Some(&mut e.agents),
        Item::HeavyCruisers => Some(&mut e.heavy_cruisers),
        Item::Carriers => Some(&mut e.carriers),
        Item::CommandShip | Item::Planets => None,
    }
}

/// Places left on government planets (`48cb:27c6`).
pub fn government_room(empire: &Empire) -> i32 {
    empire.planets.count(PlanetType::Government) * GOVERNMENT_PLACES
        - empire.generals * GENERAL_PLACES
        - empire.agents
}

/// What the buy prompt can offer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Offer {
    /// "Buy how many <item>?", with the MAX shown.
    UpTo(i32),
    /// "You can not afford any <item>!"
    CannotAfford,
    /// Generals and agents need room on government planets ("One
    /// government planet is required for every 50 generals" / "... for
    /// every 300 agents").
    NeedGovernmentPlanets,
    /// Colonizing: no planets left in the market, or the per-turn limit is
    /// reached.
    NoPlanetsAvailable,
    /// The command ship is complete ("You have already completed work on
    /// your command ship!").
    Complete,
}

/// Planets the per-turn limit still allows (Galaxy `+0x38E`, -1 = none).
fn planets_allowed_this_turn(empire: &Empire, galaxy: &Galaxy) -> i32 {
    let limit = galaxy.settings.planets_per_turn;
    if limit < 0 {
        i32::MAX
    } else {
        (limit - empire.turn_state.planets_bought).max(0)
    }
}

/// `61a6:010a`: `max = min(money / price, limit)`.
pub fn offer(item: Item, empire: &Empire, galaxy: &Galaxy) -> Offer {
    let price = buy_price(item, empire, galaxy);
    let limit = match item {
        Item::Generals => {
            let room = government_room(empire) / GENERAL_PLACES;
            if room <= 0 {
                return Offer::NeedGovernmentPlanets;
            }
            room
        }
        Item::Agents => {
            let room = government_room(empire);
            if room <= 0 {
                return Offer::NeedGovernmentPlanets;
            }
            room
        }
        Item::Planets => {
            let room = galaxy
                .planets_market
                .min(planets_allowed_this_turn(empire, galaxy));
            if room <= 0 {
                return Offer::NoPlanetsAvailable;
            }
            room
        }
        Item::CommandShip => {
            if empire.command_ship >= 100 {
                return Offer::Complete;
            }
            1
        }
        _ => i32::MAX,
    };
    let most = if price > 0 {
        (empire.money / price).min(limit)
    } else {
        limit
    };
    if most <= 0 {
        Offer::CannotAfford
    } else {
        Offer::UpTo(most)
    }
}

fn check_amount(item: Item, empire: &Empire, galaxy: &Galaxy, count: i32) -> Result<(), RuleError> {
    let max = match offer(item, empire, galaxy) {
        Offer::UpTo(max) => max,
        _ => 0,
    };
    if (0..=max).contains(&count) {
        Ok(())
    } else {
        Err(RuleError::InvalidAmount { max })
    }
}

/// Buys military units or agents (`61a6:010a`). Planets and the command
/// ship have their own functions.
pub fn buy(item: Item, empire: &mut Empire, galaxy: &Galaxy, count: i32) -> Result<(), RuleError> {
    check_amount(item, empire, galaxy, count)?;
    let price = buy_price(item, empire, galaxy);
    let Some(stock) = units(item, empire) else {
        return Err(RuleError::InvalidAmount { max: 0 });
    };
    *stock += count;
    empire.money = money::debit(empire.money, count * price);
    Ok(())
}

/// Colonizes planets of one type (`61a6:071e`): 3 points of score each
/// (verified on `turn5` → `turn6`).
pub fn buy_planets(
    empire: &mut Empire,
    galaxy: &mut Galaxy,
    planet_type: PlanetType,
    count: i32,
) -> Result<(), RuleError> {
    check_amount(Item::Planets, empire, galaxy, count)?;
    let price = buy_price(Item::Planets, empire, galaxy);
    colonize_at(empire, galaxy, planet_type, count, price);
    Ok(())
}

/// One purchase of the Buy Planets screen at the visit's `price`: the
/// original (`61a6:0b7f`) computes the price and the most planets once,
/// then lets the player buy several types until that most is spent, at
/// the same price. The caller keeps `count` within that most.
pub fn colonize_at(
    empire: &mut Empire,
    galaxy: &mut Galaxy,
    planet_type: PlanetType,
    count: i32,
    price: i32,
) {
    galaxy.planets_market -= count;
    empire.score += count * 3;
    empire.money = money::debit(empire.money, count * price);
    empire.planets[planet_type].count += count;
    empire.turn_state.planets_bought += count;
}

/// The most units the Selling screen accepts (`61a6:04d2`): those owned,
/// and no more than keeps the money under 2,000,000,000.
pub fn max_sale(item: Item, empire: &Empire, galaxy: &Galaxy) -> i32 {
    if !item.sellable() {
        return 0;
    }
    let price = sell_price(item, empire, galaxy).max(1);
    owned(item, empire)
        .min((money::LIMIT - empire.money) / price)
        .max(0)
}

pub fn sell(item: Item, empire: &mut Empire, galaxy: &Galaxy, count: i32) -> Result<(), RuleError> {
    let max = max_sale(item, empire, galaxy);
    if !(0..=max).contains(&count) {
        return Err(RuleError::InvalidAmount { max });
    }
    let price = sell_price(item, empire, galaxy);
    let Some(stock) = units(item, empire) else {
        return Err(RuleError::InvalidAmount { max: 0 });
    };
    *stock -= count;
    empire.money = money::credit(empire.money, count * price);
    Ok(())
}

/// "Release Planets" (`61a6:091b`): back to the market, for nothing ("You
/// receive NO money from releasing planets").
pub fn release_planets(
    empire: &mut Empire,
    galaxy: &mut Galaxy,
    planet_type: PlanetType,
    count: i32,
) -> Result<(), RuleError> {
    let max = empire.planets.count(planet_type);
    if !(0..=max).contains(&count) {
        return Err(RuleError::InvalidAmount { max });
    }
    empire.planets[planet_type].count -= count;
    galaxy.planets_market += count;
    // RE-CHECK(field): the original lowers Empire +0x192, read here as the
    // planets bought this turn [orig 61a6:091b]
    empire.turn_state.planets_bought -= count;
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandShip {
    /// Work started (5 %).
    Started,
    /// "You added some strength to your command ship."
    Strengthened,
    /// "You have already completed work on your command ship!"
    AlreadyComplete,
    /// "You can't afford to start your command ship now."
    CannotAfford,
}

/// Buying the command ship (`61a6:0384`): +5 % per purchase; once started
/// it also builds itself every turn ([`Empire::build_command_ship`]).
pub fn buy_command_ship(empire: &mut Empire, galaxy: &Galaxy) -> CommandShip {
    if empire.command_ship >= 100 {
        return CommandShip::AlreadyComplete;
    }
    let price = buy_price(Item::CommandShip, empire, galaxy);
    if empire.money < price {
        return CommandShip::CannotAfford;
    }
    let started = empire.command_ship == 0;
    // RE-CHECK(formula): no cap at 100 here in the code read; the next
    // turn's building caps it [orig 61a6:0384]
    empire.command_ship += 5;
    empire.money = money::debit(empire.money, price);
    if started {
        CommandShip::Started
    } else {
        CommandShip::Strengthened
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

    fn prices(empire: &Empire, galaxy: &Galaxy, net_worth: i32) -> Vec<i32> {
        Item::ALL
            .iter()
            .map(|&item| price_with(item, empire, galaxy, net_worth))
            .collect()
    }

    #[test]
    fn prices_of_a_new_empire_match_the_screens() {
        // Issues #7, #9, #10, turn -20.
        let empire = Empire::new(1, &GalaxySettings::default(), 0);
        assert_eq!(empire.net_worth(), 271);
        assert_eq!(
            prices(&empire, &galaxy(), empire.net_worth()),
            [140, 190, 260, 392, 5000, 1841, 2047, 966, 714]
        );
    }

    #[test]
    fn prices_at_turn_2_match_the_screens() {
        // Net worth 4340, score 605 and 168 planets, deduced from the
        // prices; few units.
        let mut empire = Empire::new(1, &GalaxySettings::default(), 0);
        empire.turn = 2;
        empire.score = 605;
        empire.planets[PlanetType::Ore].count += 168 - 27;
        assert_eq!(
            prices(&empire, &galaxy(), 4340),
            [184, 255, 340, 714, 5000, 6894, 3490, 1175, 923]
        );
    }

    #[test]
    fn prices_without_inflation() {
        let empire = samples::turn5();
        let mut g = galaxy();
        g.settings.inflation = false;
        assert_eq!(
            prices(&empire, &g, 3900),
            [183, 244, 325, 683, 8839, 13_396, 4319, 1106, 855]
        );
        assert_eq!(sell_price(Item::Soldiers, &empire, &g), 61);
    }

    #[test]
    fn buying_soldiers_costs_money() {
        let mut empire = Empire::new(1, &GalaxySettings::default(), 0);
        let g = galaxy();
        assert_eq!(
            offer(Item::Soldiers, &empire, &g),
            Offer::UpTo(10_000 / 140)
        );
        buy(Item::Soldiers, &mut empire, &g, 50).unwrap();
        assert_eq!((empire.soldiers, empire.money), (50, 10_000 - 50 * 140));
        assert_eq!(
            buy(Item::Soldiers, &mut empire, &g, 1000),
            Err(RuleError::InvalidAmount { max: 3000 / 140 })
        );
    }

    #[test]
    fn generals_and_agents_need_government_room() {
        let mut empire = Empire::new(1, &GalaxySettings::default(), 0);
        empire.money = 10_000_000;
        let g = galaxy();
        // One government planet: 300 places, 50 generals or 300 agents.
        assert_eq!(offer(Item::Generals, &empire, &g), Offer::UpTo(50));
        assert_eq!(offer(Item::Agents, &empire, &g), Offer::UpTo(300));
        buy(Item::Generals, &mut empire, &g, 40).unwrap();
        assert_eq!(offer(Item::Agents, &empire, &g), Offer::UpTo(60));
        buy(Item::Agents, &mut empire, &g, 60).unwrap();
        assert_eq!(
            offer(Item::Generals, &empire, &g),
            Offer::NeedGovernmentPlanets
        );
        assert_eq!(
            offer(Item::Agents, &empire, &g),
            Offer::NeedGovernmentPlanets
        );
    }

    #[test]
    fn colonizing_scores_3_per_planet() {
        let mut empire = Empire::new(1, &GalaxySettings::default(), 0);
        let mut g = galaxy();
        buy_planets(&mut empire, &mut g, PlanetType::Supply, 5).unwrap();
        assert_eq!(empire.planets.count(PlanetType::Supply), 5);
        assert_eq!(empire.score, 15);
        assert_eq!(empire.money, 10_000 - 5 * 1841);
        assert_eq!(g.planets_market, 95);
    }

    #[test]
    fn colonizing_respects_the_market_and_the_turn_limit() {
        let mut empire = samples::turn5();
        empire.money = 100_000_000;
        let mut g = galaxy();
        g.planets_market = 4;
        assert_eq!(offer(Item::Planets, &empire, &g), Offer::UpTo(4));
        g.planets_market = 100;
        g.settings.planets_per_turn = 10;
        buy_planets(&mut empire, &mut g, PlanetType::Ore, 7).unwrap();
        assert_eq!(offer(Item::Planets, &empire, &g), Offer::UpTo(3));
        release_planets(&mut empire, &mut g, PlanetType::Ore, 2).unwrap();
        assert_eq!(offer(Item::Planets, &empire, &g), Offer::UpTo(5));
        buy_planets(&mut empire, &mut g, PlanetType::Ore, 5).unwrap();
        assert_eq!(offer(Item::Planets, &empire, &g), Offer::NoPlanetsAvailable);
    }

    #[test]
    fn releasing_planets_pays_nothing() {
        let mut empire = samples::turn5();
        let mut g = galaxy();
        release_planets(&mut empire, &mut g, PlanetType::Petroleum, 14).unwrap();
        assert_eq!(empire.planets.count(PlanetType::Petroleum), 100);
        assert_eq!(empire.money, 0);
        assert_eq!(g.planets_market, 114);
        assert_eq!(
            release_planets(&mut empire, &mut g, PlanetType::Petroleum, 101),
            Err(RuleError::InvalidAmount { max: 100 })
        );
    }

    #[test]
    fn selling_pays_a_third_and_keeps_money_under_the_cap() {
        let mut empire = samples::turn5();
        let g = galaxy();
        let price = sell_price(Item::Fighters, &empire, &g);
        assert_eq!(price, buy_price(Item::Fighters, &empire, &g) / 3);
        sell(Item::Fighters, &mut empire, &g, 10).unwrap();
        assert_eq!((empire.fighters, empire.money), (79, 10 * price));
        // Money counts in net worth, so the price is taken once rich.
        empire.money = money::LIMIT - 1000;
        let price = sell_price(Item::Fighters, &empire, &g);
        assert_eq!(max_sale(Item::Fighters, &empire, &g), 1000 / price);
        assert_eq!(max_sale(Item::Planets, &empire, &g), 0);
        assert!(sell(Item::CommandShip, &mut empire, &g, 0).is_err());
    }

    #[test]
    fn the_command_ship_is_bought_5_percent_at_a_time() {
        let mut empire = Empire::new(1, &GalaxySettings::default(), 0);
        let g = galaxy();
        assert_eq!(buy_command_ship(&mut empire, &g), CommandShip::Started);
        assert_eq!((empire.command_ship, empire.money), (5, 5000));
        assert_eq!(buy_command_ship(&mut empire, &g), CommandShip::Strengthened);
        assert_eq!((empire.command_ship, empire.money), (10, 0));
        assert_eq!(buy_command_ship(&mut empire, &g), CommandShip::CannotAfford);
        empire.command_ship = 100;
        assert_eq!(
            buy_command_ship(&mut empire, &g),
            CommandShip::AlreadyComplete
        );
        assert_eq!(offer(Item::CommandShip, &empire, &g), Offer::Complete);
    }
}
