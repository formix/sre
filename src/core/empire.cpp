#include "core/empire.hpp"

#include "core/galaxy.hpp"

#include <algorithm>

namespace sre::core
{

namespace
{

struct StartingPlanets
{
    PlanetType type = PlanetType::petroleum;
    i32 count = 0;
    i32 base = 0;
    i32 current = 0;
};

// 48cb:0254, verified on the 25 slots of the reset1 sample.
constexpr std::array<StartingPlanets, planet_type_count> starting_planets = {{
    {.type = PlanetType::petroleum, .count = 0, .base = 1900, .current = 1900},
    {.type = PlanetType::education, .count = 3, .base = 17, .current = 39},
    {.type = PlanetType::tourism, .count = 9, .base = 2650, .current = 3100},
    {.type = PlanetType::food, .count = 1, .base = 46, .current = 53},
    {.type = PlanetType::research, .count = 1, .base = 9, .current = 11},
    {.type = PlanetType::ore, .count = 9, .base = 2200, .current = 2500},
    {.type = PlanetType::government, .count = 1, .base = 2, .current = 3},
    {.type = PlanetType::urban, .count = 3, .base = 200, .current = 210},
    {.type = PlanetType::supply, .count = 0, .base = 11, .current = 15},
    {.type = PlanetType::anti_pollution, .count = 0, .base = 10, .current = 10},
}};

} // namespace

Empire make_empire(const GalaxySettings& settings, i64 now)
{
    Empire empire;
    empire.created = now;
    empire.last_played = now;
    for (const auto& start : starting_planets)
    {
        empire.planets[start.type] = {.count = start.count,
                                      .base_production = start.base,
                                      .current_production = start.current};
    }
    empire.turn = static_cast<i16>(-settings.protection_turns);
    empire.next_allowance = empire.turn;
    return empire;
}

// 1c59:028b, verified (3900 on the turn-5 sample).
i32 net_worth(const Empire& empire)
{
    i32 worth = empire.planets.total() * (10 - empire.violence);
    worth += empire.money / 100'000;
    worth += empire.agents * 7;
    worth += empire.soldiers + empire.fighters;
    worth += empire.heavy_cruisers * 3 + empire.light_cruisers * 3;
    worth += empire.defense_stations * 2;
    worth += empire.carriers * 3 + empire.generals * 2;
    worth += empire.population / (empire.tax_rate + 10);
    worth += empire.command_ship;
    worth += empire.bank / 110'000 - empire.pollution;
    return std::max(worth, 0);
}

} // namespace sre::core
