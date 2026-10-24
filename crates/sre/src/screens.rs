//! The screens that only report: status, production, population, civil
//! war, desertions and scores.

use sre_core::civil_war::{CivilWarReport, CivilWarSize, RiotSize, Uprising};
use sre_core::empire::{Empire, Military};
use sre_core::food::Demand;
use sre_core::planets::PlanetType;
use sre_core::population::PopulationReport;
use sre_core::production::ProductionReport;
use sre_ui::format::{color, number};
use sre_ui::i18n::name;
use sre_ui::{Console, Term, t};

/// Width of the status screen's labels ("Score:", "Turns Left:", ...).
const LABEL_WIDTH: usize = 13;

pub fn planet_name(planet_type: PlanetType) -> String {
    match planet_type {
        PlanetType::Petroleum => t!("planet-petroleum"),
        PlanetType::Education => t!("planet-education"),
        PlanetType::Tourism => t!("planet-tourism"),
        PlanetType::Food => t!("planet-food"),
        PlanetType::Research => t!("planet-research"),
        PlanetType::Ore => t!("planet-ore"),
        PlanetType::Government => t!("planet-government"),
        PlanetType::Urban => t!("planet-urban"),
        PlanetType::Supply => t!("planet-supply"),
        PlanetType::AntiPollution => t!("planet-anti-pollution"),
    }
}

pub fn demand_word(demand: Demand) -> String {
    match demand {
        Demand::VeryLow => t!("market-demand-very-low"),
        Demand::Low => t!("market-demand-low"),
        Demand::Moderate => t!("market-demand-moderate"),
        Demand::Medium => t!("market-demand-medium"),
        Demand::High => t!("market-demand-high"),
        Demand::Great => t!("market-demand-great"),
    }
}

fn violence_word(level: i16) -> String {
    match level {
        0 => t!("violence-0"),
        1 => t!("violence-1"),
        2 => t!("violence-2"),
        3 => t!("violence-3"),
        4 => t!("violence-4"),
        5 => t!("violence-5"),
        6 => t!("violence-6"),
        7 => t!("violence-7"),
        _ => t!("violence-unknown"),
    }
}

/// "a, b, and c" with the catalog's separators.
pub fn join(items: &[String]) -> String {
    let mut out = String::new();
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            out += &if i + 1 < items.len() {
                t!("list-separator")
            } else if items.len() == 2 {
                t!("list-pair")
            } else {
                t!("list-last")
            };
        }
        out += item;
    }
    out
}

/// A label padded to the status screen's column.
fn label<T: Term>(console: &mut Console<T>, text: &str) {
    let padding = LABEL_WIDTH.saturating_sub(text.chars().count());
    console.write(&format!("{text}{}", " ".repeat(padding)));
}

/// "[Name=value] " for the Military and Planets lines.
fn bracket(label: &str, value: i64, percent: bool) -> String {
    format!(
        "[{label}={}{}] ",
        number(value),
        if percent { "%" } else { "" }
    )
}

/// The status screen (turn step 1, `48cb:11be`). `turns_left` is the
/// count to show (one less during a turn).
pub fn status<T: Term>(console: &mut Console<T>, empire: &Empire, turns_left: i16) {
    console.newline();
    console.title(&t!("status-title"));
    console.line(&format!(
        "{}-*{}*-{}",
        color::NAME,
        empire.name,
        color::NORMAL
    ));
    label(console, &t!("status-score"));
    console.line(&number(empire.score.into()));
    label(console, &t!("status-turns"));
    console.line(&number(turns_left.into()));
    label(console, &t!("status-money"));
    console.write(&number(empire.money.into()));
    if empire.bank > 0 {
        console.write(&format!(
            "   ({})",
            t!("status-bank-savings", credits = empire.bank)
        ));
    } else if empire.bank < 0 {
        let loan = -i64::from(empire.bank);
        console.write(&format!("   ({})", t!("status-bank-loan", credits = loan)));
    }
    console.newline();
    label(console, &t!("status-population"));
    console.line(&t!(
        "status-population-value",
        millions = empire.population,
        tax_rate = empire.tax_rate
    ));
    label(console, &t!("status-food"));
    console.line(&t!("status-food-value", megatons = empire.food));
    label(console, &t!("status-covert"));
    console.line(&t!("status-covert-value", agents = empire.agents));
    label(console, &t!("status-insurgency"));
    console.line(&name(&violence_word(empire.violence)));
    label(console, &t!("status-command-ship"));
    console.line(&t!(
        "status-command-ship-value",
        percent = empire.command_ship
    ));

    let mut military = String::new();
    for (count, text) in [
        (
            empire.soldiers,
            t!("status-soldier", count = empire.soldiers),
        ),
        (
            empire.fighters,
            t!("status-fighter", count = empire.fighters),
        ),
        (
            empire.defense_stations,
            t!("status-defense-station", count = empire.defense_stations),
        ),
        (
            empire.generals,
            t!("status-general", count = empire.generals),
        ),
        (
            empire.heavy_cruisers,
            t!("status-heavy-cruiser", count = empire.heavy_cruisers),
        ),
        (
            empire.light_cruisers,
            t!("status-light-cruiser", count = empire.light_cruisers),
        ),
        (
            empire.carriers,
            t!("status-carrier", count = empire.carriers),
        ),
    ] {
        if count != 0 {
            military += &bracket(&text, count.into(), false);
        }
    }
    military += &bracket(
        &t!("status-effectiveness"),
        empire.army_effectiveness.into(),
        true,
    );
    military += &format!(
        "({})",
        t!("status-net-worth", net_worth = empire.net_worth())
    );
    label(console, &t!("status-military"));
    console.line(&military);

    let mut planets = String::new();
    for (planet_type, group) in empire.planets.iter() {
        if group.count != 0 {
            planets += &bracket(&planet_name(planet_type), group.count.into(), false);
        }
    }
    planets += &format!("({})", t!("status-total", planets = empire.planets.total()));
    label(console, &t!("status-planets"));
    console.line(&planets);

    let protection = match empire.turn {
        ..-1 => {
            let turns: i64 = -i64::from(empire.turn);
            t!("status-protection-left", turns = turns)
        }
        -1 => t!("status-last-protection"),
        year => t!("status-year", year = year),
    };
    console.line(&format!(
        "{protection}  {}",
        t!("status-turns-today", turns = turns_left)
    ));
    console.newline();
}

/// Turn step 8's report (`4629:0b58`).
pub fn production<T: Term>(console: &mut Console<T>, report: &ProductionReport) {
    console.newline();
    if let Some(food) = report.food {
        console.line(&if report.food_cut_by_pollution {
            t!("production-food-polluted", megatons = food)
        } else {
            t!("production-food", megatons = food)
        });
    }
    if report.light_cruisers > 0 {
        console.line(&t!(
            "production-light-cruisers",
            light_cruisers = report.light_cruisers
        ));
    }
    if let Some(s) = &report.supply {
        console.line(&t!(
            "production-supply",
            soldiers = s.soldiers,
            fighters = s.fighters,
            defense_stations = s.defense_stations,
            heavy_cruisers = s.heavy_cruisers,
            generals = s.generals,
            carriers = s.carriers,
            credits = s.credits
        ));
    }
    if let Some(credits) = report.ore {
        console.line(&t!("production-ore", credits = credits));
    }
    if let Some(credits) = report.tourism {
        console.line(&t!("production-tourism", credits = credits));
    }
    if let Some(credits) = report.urban {
        console.line(&t!("production-urban", credits = credits));
    }
    if let Some(credits) = report.petroleum {
        console.line(&t!("production-petroleum", credits = credits));
    }
    match report.pollution_change {
        change if change > 0 => {
            console.line(&t!("production-pollution-released", exatons = change));
        }
        change if change < 0 => {
            let removed = -i64::from(change);
            console.line(&t!("production-pollution-removed", exatons = removed));
        }
        _ => {}
    }
    if let Some(credits) = report.taxes {
        console.newline();
        console.line(&t!("production-taxes", credits = credits));
    }
}

/// Turn step 22's report (`5f37:0000`): each line only when positive.
pub fn population<T: Term>(console: &mut Console<T>, report: &PopulationReport) {
    console.newline();
    if report.born > 0 {
        console.line(&t!("population-born", millions = report.born));
    }
    if report.died > 0 {
        console.line(&if report.pollution_deaths > 0 {
            t!(
                "population-died-pollution",
                millions = report.died,
                pollution_millions = report.pollution_deaths
            )
        } else {
            t!("population-died", millions = report.died)
        });
    }
    if report.immigrated > 0 {
        console.line(&t!("population-immigrated", millions = report.immigrated));
    }
    if report.emigrated > 0 {
        console.line(&t!("population-emigrated", millions = report.emigrated));
    }
    console.line(&t!("population-net", millions = report.net_change));
    if report.love_thee {
        console.line(&t!("population-love"));
    }
}

/// "5 soldiers, 3 fighters, and 1 carrier".
fn units(lost: &Military) -> String {
    let mut items = Vec::new();
    for (count, text) in [
        (lost.soldiers, t!("unit-soldier", count = lost.soldiers)),
        (lost.fighters, t!("unit-fighter", count = lost.fighters)),
        (
            lost.defense_stations,
            t!("unit-defense-station", count = lost.defense_stations),
        ),
        (
            lost.heavy_cruisers,
            t!("unit-heavy-cruiser", count = lost.heavy_cruisers),
        ),
        (lost.generals, t!("unit-general", count = lost.generals)),
        (lost.carriers, t!("unit-carrier", count = lost.carriers)),
        (
            lost.light_cruisers,
            t!("unit-light-cruiser", count = lost.light_cruisers),
        ),
    ] {
        if count > 0 {
            items.push(format!("{} {text}", number(count.into())));
        }
    }
    join(&items)
}

/// Turn step 25's report (`44e1:07cc`).
pub fn civil_war<T: Term>(console: &mut Console<T>, report: &CivilWarReport, planets_left: i32) {
    let (cause, size) = match report.uprising {
        Uprising::CivilWar(size) => (
            t!("civil-war-cause-money"),
            match size {
                CivilWarSize::Minor => t!("civil-war-size-minor"),
                CivilWarSize::Small => t!("civil-war-size-small"),
                CivilWarSize::Large => t!("civil-war-size-large"),
                CivilWarSize::Major => t!("civil-war-size-major"),
                CivilWarSize::Disastrous => t!("civil-war-size-disastrous"),
            },
        ),
        Uprising::Riots(size) => (
            t!("civil-war-cause-food"),
            match size {
                RiotSize::Inconsequential => t!("civil-war-size-inconsequential"),
                RiotSize::Minor => t!("civil-war-size-minor"),
                RiotSize::Major => t!("civil-war-size-major"),
            },
        ),
    };
    console.newline();
    console.line(&t!(
        "civil-war-plunge",
        cause = name(&cause),
        size = name(&size)
    ));
    if report.planets_lost > 0 || report.people_killed > 0 {
        console.line(&t!(
            "civil-war-lose",
            planets = report.planets_lost,
            planets_left = planets_left,
            millions = report.people_killed
        ));
    }
    let lost = units(&report.military_lost);
    if !lost.is_empty() {
        console.line(&t!("civil-war-also-lose", units = lost));
    }
}

/// Turn step 26's desertions (`44e1:0000`).
pub fn desertions<T: Term>(console: &mut Console<T>, lost: &Military) {
    for (count, text) in [
        (lost.soldiers, t!("army-troops", soldiers = lost.soldiers)),
        (lost.generals, t!("army-generals", generals = lost.generals)),
        (lost.fighters, t!("army-fighters", fighters = lost.fighters)),
        (
            lost.heavy_cruisers,
            t!("army-heavy-cruisers", heavy_cruisers = lost.heavy_cruisers),
        ),
        (
            lost.light_cruisers,
            t!("army-light-cruisers", light_cruisers = lost.light_cruisers),
        ),
        (
            lost.defense_stations,
            t!(
                "army-defense-stations",
                defense_stations = lost.defense_stations
            ),
        ),
        (lost.carriers, t!("army-carriers", carriers = lost.carriers)),
    ] {
        if count > 0 {
            console.line(&text);
        }
    }
}

/// "List of Players/Scores", by slot with the original's letters.
pub fn scores<'a, T: Term>(
    console: &mut Console<T>,
    empires: impl IntoIterator<Item = &'a Empire>,
) {
    console.newline();
    console.title(&t!("scores-title"));
    console.line(&t!("scores-header"));
    for empire in empires {
        let letter = char::from(b'A' + empire.number as u8);
        let row = format!("({letter}) {}", empire.name);
        let padding = 40usize.saturating_sub(row.chars().count());
        console.write(&format!("{row}{}", " ".repeat(padding)));
        console.line(&t!(
            "scores-row",
            planets = empire.planets.total(),
            score = empire.score,
            net_worth = empire.net_worth()
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sre_core::galaxy::GalaxySettings;
    use sre_ui::terminal::ScriptedTerm;

    #[test]
    fn lists_read_naturally() {
        let items: Vec<String> = ["a", "b", "c"].iter().map(|s| s.to_string()).collect();
        assert_eq!(join(&items[..1]), "a");
        assert_eq!(join(&items[..2]), "a and b");
        assert_eq!(join(&items), "a, b, and c");
    }

    #[test]
    fn the_status_of_a_new_empire() {
        let mut empire = Empire::new(0, &GalaxySettings::default(), 0);
        empire.name = "Gregorious".into();
        let mut term = ScriptedTerm::new("");
        status(&mut Console::new(&mut term), &empire, 5);
        let out = term.plain_output();
        assert!(out.contains("-*Gregorious*-"), "{out}");
        assert!(out.contains("Money:       10,000"), "{out}");
        assert!(
            out.contains("Pop:         40 Million   (Tax Rate=23%)"),
            "{out}"
        );
        assert!(out.contains("Insurgency:  Peaceful"), "{out}");
        assert!(
            out.contains("[Effectiveness=100%] (Net Worth=271)"),
            "{out}"
        );
        assert!(out.contains("[Education=3] [Tourism=9]"), "{out}");
        assert!(out.contains("(Total=27)"), "{out}");
        assert!(
            out.contains("You have 20 turns of protection left."),
            "{out}"
        );
    }
}
