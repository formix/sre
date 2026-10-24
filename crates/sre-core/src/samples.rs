//! Empires decoded from the original's saved games (`re/samples/`,
//! `docs/game/verification.md`), for tests.

use crate::empire::{Empire, SupplyAllocation};
use crate::galaxy::GalaxySettings;
use crate::planets::{PlanetGroup, PlanetType};

/// "Gregorious" after 5 turns (`re/samples/turn5`, slot 0), checked against
/// `SRESCORE.TXT`: 357 planets, score 1092, net worth 3900.
pub fn turn5() -> Empire {
    let mut empire = Empire::new(0, &GalaxySettings::default(), 0);
    empire.name = "Gregorious".to_string();
    for (planet_type, count, base, current) in [
        (PlanetType::Petroleum, 114, 1900, 1900),
        (PlanetType::Education, 15, 17, 34),
        (PlanetType::Tourism, 97, 2650, 3031),
        (PlanetType::Food, 51, 46, 48),
        (PlanetType::Research, 15, 9, 9),
        (PlanetType::Ore, 29, 2200, 2455),
        (PlanetType::Government, 1, 2, 2),
        (PlanetType::Urban, 15, 200, 205),
        (PlanetType::Supply, 20, 11, 11),
        (PlanetType::AntiPollution, 0, 10, 10),
    ] {
        empire.planets[planet_type] = PlanetGroup {
            count,
            base_production: base,
            current_production: current,
        };
    }
    empire.soldiers = 118;
    empire.fighters = 89;
    empire.defense_stations = 67;
    empire.heavy_cruisers = 8;
    empire.carriers = 4;
    empire.generals = 7;
    empire.light_cruisers = 41;
    empire.score = 1092;
    empire.money = 0;
    empire.population = 1019;
    empire.pollution = 214;
    empire.food = 0;
    empire.turn = -15;
    empire.research = 376;
    empire.taxable_income = 625;
    empire.supply = SupplyAllocation::default();
    empire
}
