#include "core/maintenance.hpp"

#include <algorithm>
#include <limits>

namespace sre::core
{

namespace
{

constexpr i32 planets_market_cap = 30'000;

} // namespace

void regenerate_planets(Galaxy& galaxy, i64 now)
{
    const i64 period = i64{galaxy.settings.regeneration_seconds} + 1;
    if (now <= galaxy.last_regeneration || galaxy.settings.regeneration_seconds <= 0)
    {
        return;
    }
    if (galaxy.planets_market >= planets_market_cap)
    {
        galaxy.last_regeneration = now;
        return;
    }
    const i64 grown = (now - galaxy.last_regeneration) / period;
    if (grown > 0)
    {
        // RE-CHECK(logic): the original adds without capping the result
        // [orig 1c59:0855]
        galaxy.planets_market = static_cast<i32>(
            std::min<i64>(galaxy.planets_market + grown, std::numeric_limits<i32>::max()));
        galaxy.last_regeneration += grown * period;
    }
}

i64 run_hourly_maintenance(Galaxy& galaxy, i64 now)
{
    i64 hours = 0;
    while (now - galaxy.last_hourly > seconds_per_hour)
    {
        galaxy.last_hourly += seconds_per_hour;
        ++hours;
    }
    return hours;
}

bool daily_maintenance_due(const Galaxy& galaxy, i64 now)
{
    return now - galaxy.last_daily >= i64{galaxy.settings.days_per_interval} * seconds_per_day;
}

bool daily_update(Empire& empire)
{
    empire.turns_used = 0;
    empire.inactive_days_left = static_cast<i16>(empire.inactive_days_left - 1);
    // RE-CHECK(logic): "has collapsed" / "erased - inactive" follow the
    // default resources DeleteDeadPlayers=yes, InactiveTimeOut=10
    // [orig 5680:1f8f]
    return empire.planets.total() == 0 || empire.population == 0 || empire.inactive_days_left <= 0;
}

void finish_daily_maintenance(Galaxy& galaxy, i64 now)
{
    galaxy.last_daily = now;
    galaxy.last_hourly = now;
}

} // namespace sre::core
