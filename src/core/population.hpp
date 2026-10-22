#pragma once

#include "core/empire.hpp"
#include "core/rng.hpp"
#include "core/types.hpp"

// Population, turn step 22 (docs/game/population.md).
namespace sre::core
{

struct PopulationReport
{
    i32 births = 0;
    i32 deaths = 0;
    i32 pollution_deaths = 0; // included in deaths
    i32 immigration = 0;
    i32 emigration = 0;
    i32 net_change = 0;
    bool love = false; // "Your people love thee and hope you rule forever!"
};

PopulationReport grow_population(Empire& empire, Rng& rng);

} // namespace sre::core
