#pragma once

#include "core/types.hpp"

#include <string>

namespace sre::core
{

// The answers to the reset questions (6923:0128), with their defaults.
struct GalaxySettings
{
    bool inflation = true;         // +0x384
    i16 days_per_interval = 1;     // +0x39C, 1..14
    i16 turns_per_interval = 5;    // +0x39E, 1..12
    i16 protection_turns = 20;     // +0x3A0, 0..30
    i16 galactic_tax_rate = 15;    // +0x3B0, per 1000 credits, 0..100
    i32 planets_per_turn = -1;     // +0x38E, -1 = unlimited
    i16 regeneration_seconds = 60; // +0x38C, one planet per (this + 1) s
};

// The galaxy-wide state (docs/formats/galaxy.md).
struct Galaxy
{
    std::string name; // +0x000
    GalaxySettings settings;

    i64 started = 0;           // +0x044
    i64 last_daily = 0;        // +0x040
    i64 last_hourly = 0;       // +0x3BA
    i64 last_regeneration = 0; // +0x048

    i32 food_market = 0;               // +0x388, megatons for sale
    i32 planets_market = 0;            // +0x392, planets for sale
    i32 coordinator_treasury = 10'000; // +0x3AC
    i16 interest_rate = 3;             // +0x3BE, %
};

// A galaxy right after `sre reset`: food and planets for sale come from
// two more reset questions.
Galaxy make_galaxy(std::string name, const GalaxySettings& settings, i32 food_market,
                   i32 planets_market, i64 now);

} // namespace sre::core
