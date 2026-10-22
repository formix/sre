#include "core/coordinator.hpp"

#include <algorithm>

namespace sre::core
{

void update_score(Empire& empire)
{
    empire.score -= empire.score / 19;
    empire.score += empire.planets.total() / 6 + empire.population / (empire.tax_rate + 10);
}

void update_favor(Empire& empire)
{
    // RE-CHECK(formula): read from the code, not tested [orig 48cb:2731]
    if (empire.coordinator_favor < 0)
    {
        empire.coordinator_favor += 1;
    }
    if (empire.coordinator_favor > 0)
    {
        empire.coordinator_favor -= 2;
    }
    const i32 others = empire.planets.total() - empire.planets.count(PlanetType::petroleum);
    if (others / 10 < empire.planets.count(PlanetType::anti_pollution))
    {
        empire.coordinator_favor += 1;
    }
}

i32 pay_allowance(Empire& empire, Galaxy& galaxy)
{
    if (empire.turn < empire.next_allowance)
    {
        return 0;
    }
    const i32 divisor = empire.turn < -25 ? 400 : empire.turn < 1 ? 300 : 100;
    const i32 amount = std::max(galaxy.coordinator_treasury / divisor, 0);
    empire.money += amount;
    galaxy.coordinator_treasury -= amount;
    empire.next_allowance = static_cast<i16>(empire.turn + galaxy.settings.turns_per_interval);
    return amount;
}

} // namespace sre::core
