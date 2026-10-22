#pragma once

#include "core/empire.hpp"
#include "core/galaxy.hpp"
#include "core/planets.hpp"
#include "core/types.hpp"

#include <array>

// Civil war and riots, turn step 25 (docs/game/civil-war.md).
namespace sre::core
{

enum class CivilWarCause : u8
{
    none,
    unpaid_planets, // "Without money, ..."
    hunger,         // "Without food, ..."
};

struct CivilWarReport
{
    CivilWarCause cause = CivilWarCause::none;
    i32 percent = 0;
    // Size word: unpaid planets 0 minor .. 4 disastrous; hunger 0
    // inconsequential .. 2 major.
    i32 size = 0;
    std::array<i32, planet_type_count> planets_lost{};
    i32 planets_lost_total = 0;
    i32 people_killed = 0;
    i32 soldiers = 0;
    i32 fighters = 0;
    i32 defense_stations = 0;
    i32 heavy_cruisers = 0;
    i32 generals = 0;
    i32 carriers = 0;
    i32 light_cruisers = 0;
    i32 aid_offered = 0; // the Coordinator's offer, 0 = none
};

// Applies a planned civil war or the hunger riots (44e1:07cc).
CivilWarReport civil_war(Empire& empire, Galaxy& galaxy);

// The player accepts the Coordinator's aid offered in the report.
void accept_aid(Empire& empire, i32 amount);

} // namespace sre::core
