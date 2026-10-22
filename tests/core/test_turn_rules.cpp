// The numbers come from the original game (re-check issues and samples,
// docs/game/verification.md): each test replays what SRE 0.994b did.
#include "core/civil_war.hpp"
#include "core/coordinator.hpp"
#include "core/expenses.hpp"
#include "core/maintenance.hpp"
#include "core/population.hpp"
#include "core/production.hpp"
#include "core/turn.hpp"

#include <catch2/catch_test_macros.hpp>

#include <vector>

using namespace sre::core;

namespace
{

Empire empire_with(PlanetType type, i32 count, i32 production)
{
    Empire empire = make_empire(GalaxySettings{}, 0);
    for (const auto other : all_planet_types)
    {
        empire.planets[other].count = 0;
    }
    empire.planets[type].count = count;
    empire.planets[type].current_production = production;
    empire.population = 0;
    return empire;
}

void set_planets(Empire& empire, i32 total, i32 petroleum)
{
    for (const auto type : all_planet_types)
    {
        empire.planets[type].count = 0;
    }
    empire.planets[PlanetType::petroleum].count = petroleum;
    empire.planets[PlanetType::ore].count = total - petroleum;
}

} // namespace

TEST_CASE("a new empire has the original starting values", "[empire]")
{
    GalaxySettings settings;
    settings.protection_turns = 20;
    const Empire empire = make_empire(settings, 123);
    REQUIRE(empire.planets.total() == 27);
    REQUIRE(empire.money == 10'000);
    REQUIRE(empire.population == 40);
    REQUIRE(empire.turn == -20);
    REQUIRE(empire.next_allowance == -20);
    REQUIRE(empire.planets[PlanetType::tourism].current_production == 3'100);
    REQUIRE(empire.army_effectiveness == 100);
}

TEST_CASE("oil price counts only the existing empires (port difference)", "[production]")
{
    std::vector<Empire> empires(1, make_empire(GalaxySettings{}, 0));
    set_planets(empires.at(0), 61, 15);
    REQUIRE(oil_price(empires) == 732); // the original: 8508

    empires.push_back(make_empire(GalaxySettings{}, 0));
    set_planets(empires.at(0), 221, 25);
    set_planets(empires.at(1), 94, 20);
    REQUIRE(oil_price(empires) == 1'718); // the original: 5105

    set_planets(empires.at(1), 168, 40);
    REQUIRE(oil_price(empires) == 1'556); // the original: 4040
    REQUIRE(oil_price({}) == 700);
}

TEST_CASE("supply planets (issue #6 screenshot)", "[production]")
{
    Empire empire = empire_with(PlanetType::supply, 35, 11);
    Rng rng(1, 1);
    const ProductionReport report = produce(empire, 1'900, rng);
    REQUIRE(report.supply.soldiers == 77);
    REQUIRE(report.supply.fighters == 59);
    REQUIRE(report.supply.defense_stations == 45);
    REQUIRE(report.supply.heavy_cruisers == 6);
    REQUIRE(report.supply.generals == 5);
    REQUIRE(report.supply.carriers == 4);
    REQUIRE(report.supply.credits == 1'000);
    REQUIRE(empire.soldiers == 77);
}

TEST_CASE("light cruisers from research planets (issues #6, #10)", "[production]")
{
    Rng rng(1, 1);
    Empire empire = empire_with(PlanetType::research, 15, 0);
    empire.light_cruisers = 59;
    REQUIRE(produce(empire, 1'900, rng).light_cruisers == 15);
    empire.light_cruisers = 74;
    REQUIRE(produce(empire, 1'900, rng).light_cruisers == 13);
}

TEST_CASE("urban, petroleum and taxes (issues #6, #9)", "[production]")
{
    Rng rng(1, 1);
    Empire urban = empire_with(PlanetType::urban, 17, 200);
    REQUIRE(produce(urban, 1'900, rng).urban == 3'400);

    Empire oil = empire_with(PlanetType::petroleum, 40, 1'900);
    const ProductionReport report = produce(oil, 4'040, rng);
    REQUIRE(report.petroleum == 161'600);
    REQUIRE(report.pollution_change == 40);

    Empire people = empire_with(PlanetType::food, 0, 0);
    people.population = 1'114;
    REQUIRE(produce(people, 1'900, rng).taxes == 76'866);
    people.population = 40;
    REQUIRE(produce(people, 1'900, rng).taxes == 2'760);
}

TEST_CASE("production drifts toward the base (turn5 -> turn6 sample)", "[production]")
{
    Empire empire = make_empire(GalaxySettings{}, 0);
    empire.planets[PlanetType::ore].current_production = 2'455;
    empire.planets[PlanetType::tourism].current_production = 3'031;
    empire.planets[PlanetType::education].current_production = 34;
    empire.planets[PlanetType::food].current_production = 48;
    empire.planets[PlanetType::urban].current_production = 205;
    drift_production(empire);
    REQUIRE(empire.planets[PlanetType::ore].current_production == 2'447);
    REQUIRE(empire.planets[PlanetType::tourism].current_production == 3'019);
    REQUIRE(empire.planets[PlanetType::education].current_production == 33);
    REQUIRE(empire.planets[PlanetType::food].current_production == 47);
    REQUIRE(empire.planets[PlanetType::urban].current_production == 204);
}

TEST_CASE("the bill and buying back effectiveness (issue #11)", "[expenses]")
{
    Galaxy galaxy;
    galaxy.settings.galactic_tax_rate = 15;
    Empire empire = make_empire(GalaxySettings{}, 0);
    set_planets(empire, 168, 40);
    empire.turn = -15;
    empire.soldiers = 313;
    empire.fighters = 226;
    empire.defense_stations = 163;
    empire.heavy_cruisers = 22;
    empire.light_cruisers = 44;
    empire.generals = 18;
    empire.army_effectiveness = 78;
    empire.taxable_income = 311;
    empire.money = 442'018;

    const Bill bill = compute_bill(empire, galaxy);
    REQUIRE(bill.planets == 165'480);
    REQUIRE(bill.military == 3'049);
    REQUIRE(bill.effectiveness == 300);
    REQUIRE(bill.donation == 4'665);
    REQUIRE(bill.violence == 0);

    Bill paid = bill;
    paid.effectiveness = 150;
    REQUIRE(underpaid(bill, paid));
    Rng rng(1, 1);
    pay_bill(empire, galaxy, bill, paid, rng);
    REQUIRE(empire.army_effectiveness == 88);
    REQUIRE(empire.money == 442'018 - paid.total());
    REQUIRE_FALSE(empire.turn_state.planned_civil_war);
}

TEST_CASE("automatic payment pays the lines in order", "[expenses]")
{
    Bill bill;
    bill.planets = 100;
    bill.military = 50;
    bill.donation = 30;
    const Bill paid = automatic_payment(bill, 120);
    REQUIRE(paid.planets == 100);
    REQUIRE(paid.military == 20);
    REQUIRE(paid.donation == 0);
}

TEST_CASE("score (turn5 -> turn6 sample)", "[score]")
{
    Empire empire = make_empire(GalaxySettings{}, 0);
    set_planets(empire, 414, 0);
    empire.population = 1'268;
    empire.score = 1'263;
    update_score(empire);
    REQUIRE(empire.score == 1'304);
}

TEST_CASE("the Coordinator's allowance (issue #9)", "[coordinator]")
{
    Galaxy galaxy;
    galaxy.coordinator_treasury = 9'980;
    galaxy.settings.turns_per_interval = 5;
    Empire empire = make_empire(GalaxySettings{}, 0);
    REQUIRE(pay_allowance(empire, galaxy) == 33);
    REQUIRE(empire.next_allowance == -15);
    REQUIRE(galaxy.coordinator_treasury == 9'947);
    empire.turn = -16;
    REQUIRE(pay_allowance(empire, galaxy) == 0);
}

TEST_CASE("hunger riots (issue #1)", "[civil war]")
{
    Galaxy galaxy;
    Empire empire = make_empire(GalaxySettings{}, 0);
    for (const auto type : all_planet_types)
    {
        empire.planets[type].count = 0;
    }
    empire.planets[PlanetType::tourism].count = 39;
    empire.planets[PlanetType::food].count = 51;
    empire.planets[PlanetType::research].count = 28;
    empire.planets[PlanetType::urban].count = 33;
    empire.planets[PlanetType::ore].count = 12;
    empire.population = 316;
    empire.heavy_cruisers = 106;
    empire.soldiers = 15;
    empire.turn_state.insurgents = true;
    empire.turn_state.insurgent_strength = 15;

    const CivilWarReport report = civil_war(empire, galaxy);
    REQUIRE(report.cause == CivilWarCause::hunger);
    REQUIRE(report.percent == 4);
    REQUIRE(report.size == 0); // "inconsequential"
    REQUIRE(report.people_killed == 12);
    REQUIRE(empire.population == 304);
    REQUIRE(report.planets_lost_total == 5);
    REQUIRE(report.heavy_cruisers == 4);
    REQUIRE(report.soldiers == 0);
    REQUIRE(empire.violence == 1);
    REQUIRE(galaxy.planets_market == 5);
}

TEST_CASE("a hungry army loses effectiveness at the end of the turn (issue #2)", "[expenses]")
{
    Empire empire = make_empire(GalaxySettings{}, 0);
    empire.turn_state.effectiveness_change = -19;
    empire.turn_state.army_shortfall = true;
    const ArmyLosses losses = apply_army_shortfall(empire);
    REQUIRE(empire.army_effectiveness == 81);
    REQUIRE(losses.soldiers == 0);
}

TEST_CASE("turns and the daily maintenance", "[maintenance]")
{
    GalaxySettings settings;
    Galaxy galaxy = make_galaxy("Test", settings, 70'000, 100, 1'000'000);
    Empire empire = make_empire(settings, 1'000'000);
    begin_turn(empire);
    end_turn(empire);
    REQUIRE(empire.turn == -19);
    REQUIRE(turns_left(empire, galaxy) == 4);

    REQUIRE_FALSE(daily_maintenance_due(galaxy, 1'000'000 + seconds_per_day - 1));
    REQUIRE(daily_maintenance_due(galaxy, 1'000'000 + seconds_per_day));
    REQUIRE_FALSE(daily_update(empire));
    REQUIRE(turns_left(empire, galaxy) == 5);
    REQUIRE(empire.inactive_days_left == 3);
}

TEST_CASE("population is reproducible for a seed and never negative", "[population]")
{
    Empire first = make_empire(GalaxySettings{}, 0);
    Empire second = first;
    Rng rng_a(9, 9);
    Rng rng_b(9, 9);
    const PopulationReport a = grow_population(first, rng_a);
    const PopulationReport b = grow_population(second, rng_b);
    REQUIRE(a.net_change == b.net_change);
    REQUIRE(first.population == second.population);
    REQUIRE(first.population >= 0);
    REQUIRE(a.net_change == a.births + a.immigration - a.emigration - a.deaths);
}
