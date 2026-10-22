#pragma once

#include "core/planets.hpp"
#include "core/types.hpp"

#include <array>
#include <string>

namespace sre::core
{

struct GalaxySettings;

// What earlier turn steps leave for later ones (Empire +0x1C4..+0x226).
// Cleared at the start of every turn (observed in issue #10).
struct TurnState
{
    bool planned_civil_war = false;                      // +0x1C4 bit 0: planets left unpaid
    bool insurgents = false;                             // +0x1C4 bit 1: people left hungry
    bool army_shortfall = false;                         // +0x1C4 bit 3: army unpaid or hungry
    i8 effectiveness_change = 0;                         // +0x1C5
    i8 effectiveness_after_pay = 0;                      // +0x1C6, < 0 = desertions
    std::array<i32, planet_type_count> civil_war_plan{}; // +0x1C7
    i32 insurgent_strength = 0;                          // +0x223
    // RE-CHECK(field): Empire +0x192, read as the planets bought this turn
    // (the per-turn limit, Galaxy +0x38E) [orig 61a6:091b]
    i32 planets_bought = 0;
};

// The steps of a turn that have been completed (docs/game/turn.md).
enum class TurnStep : u8
{
    none,       // no turn under way
    production, // production done, the bill comes next
    expenses,   // bill paid, the food market comes next
    market,     // market left, feeding comes next
    feeding,    // people and army fed, spending comes next
    spending,   // Government Spending left, the end of the turn comes next
};

// Supply-planet production shares, % (Empire +0x297..+0x29C).
struct SupplyAllocation
{
    i8 soldiers = 20;
    i8 fighters = 20;
    i8 defense_stations = 20;
    i8 heavy_cruisers = 20;
    i8 carriers = 10;
    i8 generals = 10;
};

// One empire (docs/formats/empire.md); comments give the original offsets.
struct Empire
{
    std::string name;    // +0x002
    std::string owner;   // Linux login (the original's BBS user, PLAYER.II)
    i64 created = 0;     // +0x024, seconds since the epoch
    i64 last_played = 0; // +0x028

    Planets planets; // +0x02C

    i32 soldiers = 0;         // +0x154
    i32 fighters = 0;         // +0x158
    i32 defense_stations = 0; // +0x15C
    i32 heavy_cruisers = 0;   // +0x160
    i32 carriers = 0;         // +0x164
    i32 generals = 0;         // +0x168
    i32 light_cruisers = 0;   // +0x2F0
    i32 agents = 0;           // +0x22B

    i8 army_effectiveness = 100; // +0x170, %
    i8 command_ship = 0;         // +0x171, % completed
    i32 score = 0;               // +0x174
    i32 money = 10'000;          // +0x17C
    i32 population = 40;         // +0x184, millions
    i32 pollution = 0;           // +0x188, exatons
    i32 food = 0;                // +0x18C, megatons
    i16 violence = 0;            // +0x190, 0..7
    i16 turn = -20;              // +0x194, < 0 = under protection
    i16 turns_used = 0;          // +0x196, in this maintenance interval
    i16 next_allowance = -20;    // +0x19A
    i32 bank = 0;                // +0x19C, < 0 = loan
    i32 loan_payment = 0;        // +0x1A4
    i8 tax_rate = 23;            // +0x1AA, %
    i8 draft_rate = 5;           // +0x1AD, %
    i32 coordinator_favor = 0;   // +0x1B0
    i32 efficiency = 0;          // +0x1B4
    i32 taxable_income = 0;      // +0x1BC, last turn's income / 1000
    i32 research = 0;            // +0x293, max 100000
    SupplyAllocation supply;     // +0x297
    i16 inactive_days_left = 4;  // +0x2A1

    // How far the current turn got (the original's +0x1BA): a turn broken
    // off resumes there at the next session. 0 = no turn under way.
    TurnStep turn_step = TurnStep::none;
    TurnState turn_state;
};

// A new empire (48cb:0254, verified on all 25 slots of a reset sample).
Empire make_empire(const GalaxySettings& settings, i64 now);

// Net worth (1c59:028b, verified). Treaties and goods in transit are not
// part of the remake yet.
i32 net_worth(const Empire& empire);

} // namespace sre::core
