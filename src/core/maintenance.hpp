#pragma once

#include "core/empire.hpp"
#include "core/galaxy.hpp"
#include "core/types.hpp"

#include <span>

// Maintenance between sessions (docs/game/maintenance.md).
namespace sre::core
{

inline constexpr i64 seconds_per_hour = 3600;
inline constexpr i64 seconds_per_day = 86'400;

// Planets for sale grow by one every (regeneration_seconds + 1) seconds
// (1c59:0855), up to 30,000.
void regenerate_planets(Galaxy& galaxy, i64 now);

// Hourly maintenance (5680:0c52): the pirate teams grow. Pirates are not
// part of the remake yet, so only the clock moves. Returns the hours run.
i64 run_hourly_maintenance(Galaxy& galaxy, i64 now);

// True when the daily maintenance is due.
bool daily_maintenance_due(const Galaxy& galaxy, i64 now);

// Per-empire part of the daily maintenance (5680:1f8f): fresh turns.
// Returns true when the empire must be erased (inactive too long, or no
// planets or people left).
bool daily_update(Empire& empire);

// Days of inactivity before an empire is erased (resource InactiveTimeOut).
inline constexpr i16 inactive_timeout_days = 10;

// Galaxy part of the daily maintenance, after the empires.
void finish_daily_maintenance(Galaxy& galaxy, i64 now);

} // namespace sre::core
