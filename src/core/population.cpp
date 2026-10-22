#include "core/population.hpp"

#include <algorithm>

namespace sre::core
{

namespace
{

constexpr i32 population_cap = 2'000'000'000;

i32 rnd(Rng& rng, i32 bound)
{
    return static_cast<i32>(rng.below(static_cast<u32>(bound)));
}

} // namespace

// 5f37:0000. RE-CHECK(formula): transcribed, its random parts make it hard
// to check exactly; one sample fell inside the formula's range [orig 5f37:0000]
PopulationReport grow_population(Empire& empire, Rng& rng)
{
    const i32 population = empire.population;
    const i32 planets = empire.planets.total();
    const i32 state = empire.violence;
    const i32 tax = empire.tax_rate;
    const i32 pollution = empire.pollution;

    i32 births = (population + empire.planets.count(PlanetType::urban) * 101 + planets / 2) /
                     (rnd(rng, 10) + 23) +
                 1;
    i32 deaths = population * (population / (rnd(rng, 10) + 17)) / (planets + 1) / 10;

    i32 emigration = population * (state * state + 1) / 80;
    emigration += emigration * (tax * tax + 1) / 200;
    emigration += planets * empire.planets.count(PlanetType::tourism) / 100'000;
    emigration += pollution / 100;

    const PlanetGroup& education = empire.planets[PlanetType::education];
    i32 immigration =
        (population + 36 * education.count * education.current_production) / (state * state + 50);
    immigration = immigration * (100 - tax) * (100 - tax) / 10'000;

    deaths += empire.planets.count(PlanetType::ore) / 10;
    const i32 pollution_deaths = std::max(pollution * 10 / (planets + 1), 0);
    deaths += pollution_deaths;

    emigration = std::max(emigration, 0);
    if (population > population_cap)
    {
        immigration = 0;
        births = 0;
    }

    // Never lose more people than there are.
    for (i32 k = 0; emigration + deaths > population && k < 100; ++k)
    {
        emigration -= emigration / 7;
        deaths -= deaths / 7;
    }
    while (emigration + deaths > population)
    {
        emigration -= 1;
    }
    deaths = std::min(deaths, population);

    PopulationReport report;
    report.births = std::max(births, 0);
    report.deaths = std::max(deaths, 0);
    report.immigration = std::max(immigration, 0);
    report.emigration = std::max(emigration, 0);
    report.pollution_deaths = std::min(pollution_deaths, report.deaths);

    empire.population = std::max(
        population + report.births + report.immigration - report.emigration - report.deaths, 0);
    report.net_change = empire.population - population;

    const TurnState& turn = empire.turn_state;
    const bool troubled = turn.planned_civil_war || turn.insurgents || turn.army_shortfall;
    report.love = rnd(rng, 10) == 0 && !troubled && empire.pollution == 0 &&
                  empire.coordinator_favor > 0 && empire.violence == 0;
    return report;
}

} // namespace sre::core
