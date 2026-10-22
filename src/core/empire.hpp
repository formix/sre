#pragma once

#include "core/types.hpp"

#include <string>

namespace sre::core
{

// One empire (docs/formats/empire.md). Only the fields used by the rules
// written so far; offsets are those of the original EMPIRE.II record.
struct Empire
{
    std::string name;   // +0x002
    i32 soldiers = 0;   // +0x154
    i32 money = 0;      // +0x17C
    i32 population = 0; // +0x184, millions
    i32 food = 0;       // +0x18C, megatons
};

} // namespace sre::core
