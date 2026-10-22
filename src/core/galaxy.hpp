#pragma once

#include "core/types.hpp"

namespace sre::core
{

// The galaxy-wide state (docs/formats/galaxy.md). Only the fields used by
// the rules written so far; offsets are those of the original GALAXY.II.
struct Galaxy
{
    i32 food_market = 0;          // +0x388, megatons for sale
    i32 coordinator_treasury = 0; // +0x3AC
};

} // namespace sre::core
