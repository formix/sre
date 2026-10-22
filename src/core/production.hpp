#pragma once

#include "core/empire.hpp"
#include "core/rng.hpp"
#include "core/types.hpp"

#include <span>

// Production, turn step 8 (docs/game/production.md).
namespace sre::core
{

struct SupplyOutput
{
    i32 soldiers = 0;
    i32 fighters = 0;
    i32 defense_stations = 0;
    i32 heavy_cruisers = 0;
    i32 generals = 0;
    i32 carriers = 0;
    i32 credits = 0;
};

// What the production report prints, in its order.
struct ProductionReport
{
    i32 food = 0;
    bool food_cut_by_pollution = false;
    i32 light_cruisers = 0;
    SupplyOutput supply;
    bool has_supply = false;
    i32 ore = 0;
    bool has_ore = false;
    i32 tourism = 0;
    bool has_tourism = false;
    i32 urban = 0;
    bool has_urban = false;
    i32 petroleum = 0;
    bool has_petroleum = false;
    i32 pollution_change = 0; // > 0 released, < 0 removed
    i32 taxes = 0;
};

// Petroleum price per planet (5221:03b4, stored in Galaxy +0x3B6):
// 300 x planets / (petroleum planets + 10), clamped to 700..100000. Port
// difference (decided 2026-10-21): only existing empires count; the
// original also counted each unused slot as 27 planets without petroleum
// (verified in docs/game/production.md), which kept prices high in a
// young galaxy.
i32 oil_price(std::span<const Empire> empires);

// Applies the turn's production to the empire and reports it.
ProductionReport produce(Empire& empire, i32 petroleum_price, Rng& rng);

// Turn step 27 (14f6:02a6, verified): each type's production per planet
// moves toward its base value.
void drift_production(Empire& empire);

} // namespace sre::core
