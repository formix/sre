#include "core/turn.hpp"

#include <algorithm>

namespace sre::core
{

void begin_turn(Empire& empire)
{
    empire.turn_state = TurnState{};
}

void end_turn(Empire& empire)
{
    empire.turns_used = static_cast<i16>(empire.turns_used + 1);
    empire.turn = static_cast<i16>(empire.turn + 1);
}

i16 turns_left(const Empire& empire, const Galaxy& galaxy)
{
    return static_cast<i16>(std::max(galaxy.settings.turns_per_interval - empire.turns_used, 0));
}

} // namespace sre::core
