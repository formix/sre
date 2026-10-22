#pragma once

#include "core/empire.hpp"
#include "core/galaxy.hpp"
#include "core/types.hpp"

#include <system_error>

// Food market and feeding, turn step 12 (docs/game/food.md).
namespace sre::core
{

struct FoodNeeds
{
    i32 people = 0;
    i32 army = 0;
};

struct FoodPrices
{
    i16 buy = 0;
    i16 sell = 0;
};

struct FeedingResult
{
    bool people_underfed = false;
    i32 insurgent_strength = 0; // Empire +0x223: people left hungry
    bool army_underfed = false;
    i8 effectiveness_change = 0; // Empire +0x1C5 candidate, -39..0
};

// Food the people and the army need this turn.
FoodNeeds food_needs(const Empire& empire);

// Price per megaton for a market holding `market + quantity` megatons.
i16 food_price(i32 market, i32 quantity);

// Buy and sell prices shown when the market opens; they do not change
// while it stays open.
FoodPrices food_prices(const Galaxy& galaxy, const Empire& empire);

// Most megatons the empire can buy at these prices.
i32 max_food_purchase(const Galaxy& galaxy, const Empire& empire, const FoodPrices& prices);

std::error_code buy_food(Galaxy& galaxy, Empire& empire, const FoodPrices& prices, i32 amount);
std::error_code sell_food(Galaxy& galaxy, Empire& empire, const FoodPrices& prices, i32 amount);

// Gives food to the people, then to the army, each capped by its need and
// by the stock, reports the shortfalls and records them in the turn state
// for the civil war and army steps.
FeedingResult feed(Empire& empire, const FoodNeeds& needs, i32 to_people, i32 to_army);

} // namespace sre::core
