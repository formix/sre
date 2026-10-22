#include "core/civil_war.hpp"

#include <algorithm>

namespace sre::core
{

namespace
{

// 1c59:0009: violence level + 1, at most 7.
void violence_up(Empire& empire)
{
    empire.violence = static_cast<i16>(std::min(empire.violence + 1, 7));
}

// 44e1:04f2. Verified for heavy cruisers (issue #1): rounded down.
void lose_military(Empire& empire, i32 percent, CivilWarReport& report)
{
    const auto lose = [percent](i32& units)
    {
        const i32 lost = units * percent / 100;
        units -= lost;
        return lost;
    };
    report.soldiers = lose(empire.soldiers);
    report.fighters = lose(empire.fighters);
    report.defense_stations = lose(empire.defense_stations);
    report.heavy_cruisers = lose(empire.heavy_cruisers);
    report.generals = lose(empire.generals);
    report.carriers = lose(empire.carriers);
    report.light_cruisers = lose(empire.light_cruisers);
}

void release_planets(Empire& empire, Galaxy& galaxy, std::size_t index, i32 loss,
                     CivilWarReport& report)
{
    empire.planets[all_planet_types.at(index)].count -= loss;
    galaxy.planets_market += loss;
    report.planets_lost.at(index) = loss;
    report.planets_lost_total += loss;
}

i32 planned_size(i32 percent)
{
    if (percent < 20)
    {
        return 0;
    }
    if (percent < 30)
    {
        return 1;
    }
    if (percent < 50)
    {
        return 2;
    }
    return percent < 70 ? 3 : 4;
}

// The Coordinator's offer to rebuild (end of 44e1:07cc).
i32 aid_offer(const Empire& empire, i32 percent)
{
    const i32 units = empire.soldiers + empire.fighters + empire.defense_stations +
                      empire.heavy_cruisers + empire.agents;
    const i32 planets = empire.planets.total();
    if (empire.coordinator_favor >= 25 && percent > 25 &&
        i64{empire.money} + empire.bank < 100'000'000 && units < 2000 && planets < 300)
    {
        return std::min(empire.coordinator_favor, 100) * planets * 15;
    }
    return 0;
}

} // namespace

CivilWarReport civil_war(Empire& empire, Galaxy& galaxy)
{
    const TurnState& state = empire.turn_state;
    CivilWarReport report;
    if (state.planned_civil_war)
    {
        // RE-CHECK(formula): read from the code, not tested [orig 44e1:07cc]
        report.cause = CivilWarCause::unpaid_planets;
        violence_up(empire);
        for (std::size_t i = 0; i < planet_type_count; ++i)
        {
            const i32 loss =
                std::min(state.civil_war_plan.at(i), empire.planets[all_planet_types.at(i)].count);
            release_planets(empire, galaxy, i, loss, report);
        }
        const i32 planets = empire.planets.total();
        report.percent = planets > 0 ? report.planets_lost_total * 100 / planets : 0;
        report.people_killed = empire.population * report.percent / 100;
        empire.population -= report.people_killed;
        lose_military(empire, report.percent, report);
        report.size = planned_size(report.percent);
    }
    else if (state.insurgents)
    {
        // Verified exactly (issue #1): the population is the one after this
        // turn's growth.
        report.cause = CivilWarCause::hunger;
        report.percent = empire.population > 0
                             ? std::clamp(state.insurgent_strength * 100 / empire.population, 0, 30)
                             : 0;
        report.people_killed = empire.population * report.percent / 100;
        empire.population -= report.people_killed;
        violence_up(empire);
        for (std::size_t i = 0; i < planet_type_count; ++i)
        {
            const i32 loss = empire.planets[all_planet_types.at(i)].count * report.percent / 100;
            release_planets(empire, galaxy, i, loss, report);
        }
        lose_military(empire, report.percent, report);
        report.size = report.percent < 10 ? 0 : report.percent < 20 ? 1 : 2;
    }
    if (report.cause != CivilWarCause::none)
    {
        report.aid_offered = aid_offer(empire, report.percent);
    }
    return report;
}

void accept_aid(Empire& empire, i32 amount)
{
    empire.coordinator_favor -= 25;
    empire.money += amount;
}

} // namespace sre::core
