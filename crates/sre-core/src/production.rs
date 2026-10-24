//! Production, turn step 8, and the production drift, turn step 27
//! (`docs/game/production.md`).

use crate::empire::Empire;
use crate::money;
use crate::planets::PlanetType;
use crate::rng::Rng;

const RESEARCH_CAP: i32 = 100_000;

/// What the supply planets built.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SupplyOutput {
    pub soldiers: i32,
    pub fighters: i32,
    pub defense_stations: i32,
    pub heavy_cruisers: i32,
    pub carriers: i32,
    pub generals: i32,
    /// The production points left over, sold for credits.
    pub credits: i32,
}

/// What the production report prints. `None` = no planets of that type,
/// so no report line.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProductionReport {
    pub food: Option<i32>,
    /// Pollution cut the harvest ("were grown, due to excessive pollution").
    pub food_cut_by_pollution: bool,
    pub ore: Option<i32>,
    pub supply: Option<SupplyOutput>,
    pub tourism: Option<i32>,
    pub urban: Option<i32>,
    pub petroleum: Option<i32>,
    /// Change of the pollution by petroleum and anti-pollution planets.
    pub pollution_change: i32,
    pub research: Option<i32>,
    pub taxes: Option<i32>,
    pub light_cruisers: i32,
}

/// The petroleum price per planet (`48cb:1196` → `5221:03b4`, verified):
/// `300 × planets / (petroleum planets + 10)` over the galaxy, clamped to
/// 700..100,000.
///
/// Remake difference (decision of 2026-10-21): only existing empires count;
/// the original also counted the unused slots' 27 starting planets.
pub fn oil_price<'a>(empires: impl IntoIterator<Item = &'a Empire>) -> i32 {
    let mut planets: i32 = 0;
    let mut petroleum: i32 = 0;
    for empire in empires {
        planets += empire.planets.total();
        petroleum += empire.planets.count(PlanetType::Petroleum);
    }
    // RE-CHECK(flow): 48cb:1196 returns a fixed 1900 when the flag DS:3ee6
    // is 0; the flag was set in every sample [orig 48cb:1196]
    (300 * planets / (petroleum + 10)).clamp(700, 100_000)
}

/// Each income goes to money and, in thousands, to the taxable income.
fn earn(empire: &mut Empire, taxable: &mut i32, amount: i32) {
    empire.money = money::credit(empire.money, amount);
    *taxable += amount / 1000;
}

/// Turn step 8 (`4629:0000`, then the light cruisers of `4629:0b58`).
///
/// `oil_price` is [`oil_price`] over the galaxy. `trade_partners` holds,
/// in slot order, the population of each named empire this one has a Free
/// Trade Agreement with.
///
/// The random draws come in this order: one per ore planet (only below
/// 100 ore planets), two for tourism, one per trade partner.
pub fn produce(
    empire: &mut Empire,
    oil_price: i32,
    trade_partners: &[i32],
    rng: &mut Rng,
) -> ProductionReport {
    use PlanetType::*;

    let count = |e: &Empire, t: PlanetType| e.planets.count(t);
    let prod = |e: &Empire, t: PlanetType| e.planets[t].current_production;
    let state = i32::from(empire.violence);
    let mut report = ProductionReport::default();
    let mut taxable: i32 = 0;

    if count(empire, Food) != 0 {
        let grown = count(empire, Food) * prod(empire, Food);
        let food = (grown - empire.pollution / 10).max(0);
        // RE-CHECK(flow): which report line the original picks; the
        // pollution line is assumed when pollution cut the harvest
        // [orig 4629:0b58]
        report.food_cut_by_pollution = food < grown;
        empire.food += food;
        report.food = Some(food);
    }

    if count(empire, Ore) != 0 {
        let planets = count(empire, Ore);
        let mut ore = planets * prod(empire, Ore);
        if planets < 100 {
            for _ in 0..planets {
                ore += rng.rnd(100);
            }
        }
        let ore = ore.max(0);
        earn(empire, &mut taxable, ore);
        report.ore = Some(ore);
    }

    if count(empire, Supply) != 0 {
        let points = count(empire, Supply) * prod(empire, Supply);
        let share = empire.supply;
        let out_of = |pct: i8, divisor: i32| points * i32::from(pct) / divisor;
        let mut out = SupplyOutput {
            soldiers: out_of(share.soldiers, 100),
            fighters: out_of(share.fighters, 130),
            defense_stations: out_of(share.defense_stations, 170),
            generals: out_of(share.generals, 700),
            carriers: out_of(share.carriers, 950),
            heavy_cruisers: out_of(share.heavy_cruisers, 1200),
            credits: 0,
        };
        let spent = (out.soldiers * 10
            + out.fighters * 13
            + out.defense_stations * 17
            + out.generals * 70
            + out.carriers * 95
            + out.heavy_cruisers * 120)
            / 10;
        out.credits = (points - spent) * 100;
        empire.soldiers += out.soldiers;
        empire.fighters += out.fighters;
        empire.defense_stations += out.defense_stations;
        empire.generals += out.generals;
        empire.carriers += out.carriers;
        empire.heavy_cruisers += out.heavy_cruisers;
        earn(empire, &mut taxable, out.credits);
        report.supply = Some(out);
    }

    if count(empire, Tourism) != 0 {
        let a = rng.rnd(1000);
        let b = rng.rnd(1000);
        let tourism = count(empire, Tourism)
            * (prod(empire, Tourism) + a - b - state * 350 - empire.pollution / 10);
        let tourism = tourism.max(0);
        earn(empire, &mut taxable, tourism);
        report.tourism = Some(tourism);
    }

    if count(empire, Urban) != 0 {
        // state × state is a 16-bit product, the rest 32-bit [orig 4629:0681]
        let urban = (count(empire, Urban) * (prod(empire, Urban) - state * state)).max(0);
        earn(empire, &mut taxable, urban);
        report.urban = Some(urban);
    }

    let pollution_before = empire.pollution;
    if count(empire, Petroleum) != 0 {
        let oil = (count(empire, Petroleum) * oil_price).max(0);
        earn(empire, &mut taxable, oil);
        if oil_price > 10_000 {
            taxable += oil / 3000;
        }
        empire.pollution += count(empire, Petroleum).max(0);
        report.petroleum = Some(oil);
    }

    if count(empire, AntiPollution) != 0 {
        let cleaned =
            (count(empire, AntiPollution) * prod(empire, AntiPollution)).clamp(0, empire.pollution);
        empire.pollution = (empire.pollution - cleaned).max(0);
    }
    report.pollution_change = empire.pollution - pollution_before;

    if count(empire, Research) != 0 {
        let points = (count(empire, Research) * prod(empire, Research)).max(0);
        empire.research = (empire.research + points).min(RESEARCH_CAP);
        report.research = Some(points);
    }

    if empire.population > 0 {
        let mut taxes = empire.population * i32::from(empire.tax_rate) * 3 / (state + 1);
        for &population in trade_partners {
            taxes += rng.rnd(16) * population;
        }
        let taxes = taxes.max(0);
        earn(empire, &mut taxable, taxes);
        report.taxes = Some(taxes);
    }

    empire.taxable_income = taxable;

    let research_planets = count(empire, Research);
    if research_planets > 0 {
        let built = research_planets * 10 / (empire.light_cruisers / 70 + 10);
        if built > 0 {
            empire.light_cruisers += built;
            report.light_cruisers = built;
        }
    }
    report
}

/// Turn step 27 (`14f6:02a6`, verified): each type's current production
/// per planet moves toward its base by a thirtieth of the gap, at least 1.
pub fn drift(empire: &mut Empire) {
    for (_, group) in empire.planets.iter_mut() {
        let base = group.base_production;
        let gap = if base >= 0 {
            base - group.current_production
        } else {
            0
        };
        if gap >= 30 || gap <= -30 {
            group.current_production += gap / 30;
        } else if base > group.current_production {
            group.current_production += 1;
        } else if base < group.current_production {
            group.current_production -= 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::samples;

    #[test]
    fn supply_research_food_and_pollution_match_the_next_turn() {
        // turn5 -> turn6: production runs before the turn's purchases.
        let mut empire = samples::turn5();
        let mut rng = Rng::new(5, 6);
        let report = produce(&mut empire, 2502, &[], &mut rng);

        let supply = report.supply.unwrap();
        assert_eq!(
            (
                supply.soldiers,
                supply.fighters,
                supply.defense_stations,
                supply.heavy_cruisers,
                supply.carriers,
                supply.generals
            ),
            (44, 33, 25, 3, 2, 3)
        );
        // 220 points - (440 + 429 + 425 + 360 + 190 + 210) / 10 = 15 left.
        assert_eq!(supply.credits, 1500);
        assert_eq!((empire.soldiers, empire.fighters), (162, 122));
        assert_eq!(report.light_cruisers, 15);
        assert_eq!(empire.light_cruisers, 56);
        assert_eq!(empire.research, 376 + 135);
        assert_eq!(report.pollution_change, 114);
        assert_eq!(empire.pollution, 328);
        // 51 × 48 - 214 / 10
        assert_eq!(report.food, Some(2427));
        assert!(report.food_cut_by_pollution);
    }

    #[test]
    fn random_incomes_stay_in_their_ranges() {
        for seed in 0..50 {
            let mut empire = samples::turn5();
            let mut rng = Rng::new(seed, 0);
            let report = produce(&mut empire, 2502, &[], &mut rng);
            // 29 ore planets × 2455, plus 0..99 each
            let ore = report.ore.unwrap();
            assert!((71_195..=71_195 + 29 * 99).contains(&ore));
            // 97 × (3031 + a - b - 21), a and b in 0..999
            let tourism = report.tourism.unwrap();
            assert!((97 * (3010 - 999)..=97 * (3010 + 999)).contains(&tourism));
            assert_eq!(report.urban, Some(15 * 205));
            assert_eq!(report.petroleum, Some(114 * 2502));
            assert_eq!(report.taxes, Some(1019 * 23 * 3));

            let incomes = [ore, 1500, tourism, 3075, 114 * 2502, 1019 * 23 * 3];
            assert_eq!(empire.money, incomes.iter().sum::<i32>());
            let taxable: i32 = incomes.iter().map(|i| i / 1000).sum();
            assert_eq!(empire.taxable_income, taxable);
        }
    }

    #[test]
    fn the_same_seed_gives_the_same_turn() {
        let run = || {
            let mut empire = samples::turn5();
            let mut rng = Rng::new(42, 7);
            produce(&mut empire, 2502, &[300, 40], &mut rng);
            (empire, rng.state())
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn trade_partners_pay_taxes() {
        let mut empire = samples::turn5();
        let mut rng = Rng::new(1, 1);
        let alone = produce(&mut empire.clone(), 2502, &[], &mut rng.clone())
            .taxes
            .unwrap();
        let with = produce(&mut empire, 2502, &[1000], &mut rng).taxes.unwrap();
        // rnd(16) × 1000 more
        assert!((alone..=alone + 15_000).contains(&with));
        assert_eq!((with - alone) % 1000, 0);
    }

    #[test]
    fn violence_cuts_tourism_urban_and_taxes() {
        let mut empire = samples::turn5();
        empire.violence = 3;
        let mut rng = Rng::new(9, 9);
        let report = produce(&mut empire, 2502, &[], &mut rng);
        assert_eq!(report.urban, Some(15 * (205 - 9)));
        assert_eq!(report.taxes, Some(1019 * 23 * 3 / 4));
        assert!(report.tourism.unwrap() <= 97 * (3010 + 999 - 1050));
    }

    #[test]
    fn expensive_oil_adds_taxable_income() {
        let mut empire = samples::turn5();
        let mut rng = Rng::new(3, 3);
        let report = produce(&mut empire, 12_000, &[], &mut rng);
        let oil = report.petroleum.unwrap();
        assert_eq!(oil, 114 * 12_000);
        let others = [
            report.ore.unwrap(),
            1500,
            report.tourism.unwrap(),
            3075,
            report.taxes.unwrap(),
        ];
        let expected: i32 = others.iter().map(|i| i / 1000).sum::<i32>() + oil / 1000 + oil / 3000;
        assert_eq!(empire.taxable_income, expected);
    }

    #[test]
    fn anti_pollution_cleans_up_to_the_pollution() {
        let mut empire = samples::turn5();
        empire.planets[PlanetType::AntiPollution].count = 100; // 1000 cleaned
        let mut rng = Rng::new(0, 0);
        let report = produce(&mut empire, 2502, &[], &mut rng);
        assert_eq!(empire.pollution, 0);
        assert_eq!(report.pollution_change, -214);
    }

    #[test]
    fn research_is_capped() {
        let mut empire = samples::turn5();
        empire.research = 99_950;
        let mut rng = Rng::new(0, 0);
        produce(&mut empire, 2502, &[], &mut rng);
        assert_eq!(empire.research, 100_000);
    }

    #[test]
    fn oil_price_counts_existing_empires() {
        let empire = samples::turn5();
        // 300 × 357 / (114 + 10)
        assert_eq!(oil_price([&empire]), 863);
        let mut cheap = samples::turn5();
        cheap.planets[PlanetType::Petroleum].count = 1000;
        assert_eq!(oil_price([&cheap]), 700);
        let mut dear = samples::turn5();
        dear.planets[PlanetType::Petroleum].count = 0;
        dear.planets[PlanetType::Ore].count = 5000;
        assert_eq!(oil_price([&dear]), 100_000);
    }

    #[test]
    fn drift_matches_the_next_turn() {
        let mut empire = samples::turn5();
        drift(&mut empire);
        let current = |t| empire.planets[t].current_production;
        assert_eq!(current(PlanetType::Ore), 2447);
        assert_eq!(current(PlanetType::Tourism), 3019);
        assert_eq!(current(PlanetType::Education), 33);
        assert_eq!(current(PlanetType::Food), 47);
        assert_eq!(current(PlanetType::Urban), 204);
        assert_eq!(current(PlanetType::Petroleum), 1900);
    }
}
