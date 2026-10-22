#include "core/galaxy.hpp"

#include <utility>

namespace sre::core
{

Galaxy make_galaxy(std::string name, const GalaxySettings& settings, i32 food_market,
                   i32 planets_market, i64 now)
{
    Galaxy galaxy;
    galaxy.name = std::move(name);
    galaxy.settings = settings;
    galaxy.started = now;
    galaxy.last_daily = now;
    galaxy.last_hourly = now;
    galaxy.last_regeneration = now;
    galaxy.food_market = food_market;
    galaxy.planets_market = planets_market;
    return galaxy;
}

} // namespace sre::core
