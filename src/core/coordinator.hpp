#pragma once

#include "core/empire.hpp"
#include "core/galaxy.hpp"
#include "core/types.hpp"

// Score and the Galactic Coordinator (docs/game/turn.md, civil-war.md).
namespace sre::core
{

// Turn step 23 (48cb:26b0, verified): the score decays by a nineteenth and
// grows with planets and people. Planets bought add 3 each (buysell.md).
void update_score(Empire& empire);

// Turn step 24 (48cb:2731): the Coordinator's favor drifts toward 0 and
// rewards enough anti-pollution planets.
void update_favor(Empire& empire);

// Session start (48cb:232d, verified): the allowance, at most once per
// day's worth of turns. Returns the credits paid, 0 when none is due.
i32 pay_allowance(Empire& empire, Galaxy& galaxy);

} // namespace sre::core
