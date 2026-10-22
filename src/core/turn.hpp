#pragma once

#include "core/empire.hpp"
#include "core/galaxy.hpp"
#include "core/types.hpp"

// Turn bookkeeping (docs/game/turn.md); the steps themselves are in the
// other core files, driven in order by the program.
namespace sre::core
{

// Clears what the previous turn left (issue #10: the original clears the
// shortfall during each turn).
void begin_turn(Empire& empire);

// 48cb:2420 at the end of the last step: one more turn played.
void end_turn(Empire& empire);

[[nodiscard]] i16 turns_left(const Empire& empire, const Galaxy& galaxy);

} // namespace sre::core
