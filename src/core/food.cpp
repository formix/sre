#include "core/food.hpp"

#include "core/game_error.hpp"

#include <algorithm>
#include <limits>

namespace sre::core
{

namespace
{

constexpr i32 treasury_cap = 1'500'000'000;

i32 clamp_to_i32(i64 value)
{
    return static_cast<i32>(
        std::clamp<i64>(value, std::numeric_limits<i32>::min(), std::numeric_limits<i32>::max()));
}

} // namespace

// 512e:0105, verified (issues #2, #3, #9).
FoodNeeds food_needs(const Empire& empire)
{
    // RE-CHECK(width): the products are computed in 32 bits (LXMUL); the
    // returned width is read as 32 bits [orig 512e:0105]
    return {.people = empire.population * 38 / 100, .army = empire.soldiers * 3 / 100};
}

// 512e:0000, verified (issues #3, #9).
i16 food_price(i32 market, i32 quantity)
{
    const i32 total = std::max(market + quantity, 0);
    if (total < 160'000)
    {
        return static_cast<i16>(85 - total / 2000);
    }
    return 5;
}

FoodPrices food_prices(const Galaxy& galaxy, const Empire& empire)
{
    const FoodNeeds needs = food_needs(empire);
    const i32 surplus = empire.food - needs.people - needs.army;
    const i16 buy = food_price(galaxy.food_market, surplus);
    return {.buy = buy, .sell = static_cast<i16>(buy / 2)};
}

i32 max_food_purchase(const Galaxy& galaxy, const Empire& empire, const FoodPrices& prices)
{
    if (prices.buy <= 0)
    {
        return 0;
    }
    return std::max(std::min(empire.money / prices.buy, galaxy.food_market), 0);
}

// Verified (issue #3): money, market, food and the Coordinator's share.
std::error_code buy_food(Galaxy& galaxy, Empire& empire, const FoodPrices& prices, i32 amount)
{
    if (amount < 0)
    {
        return GameError::invalid_amount;
    }
    if (amount > galaxy.food_market)
    {
        return GameError::not_enough_in_market;
    }
    if (amount > max_food_purchase(galaxy, empire, prices))
    {
        return GameError::not_enough_money;
    }
    const i32 cost = amount * prices.buy;
    empire.money -= cost;
    if (galaxy.coordinator_treasury < treasury_cap)
    {
        galaxy.coordinator_treasury += cost / 1000;
    }
    empire.food += amount;
    galaxy.food_market -= amount;
    return {};
}

// Verified (issue #9): price, money, market and food.
std::error_code sell_food(Galaxy& galaxy, Empire& empire, const FoodPrices& prices, i32 amount)
{
    if (amount < 0)
    {
        return GameError::invalid_amount;
    }
    if (amount > empire.food)
    {
        return GameError::not_enough_food;
    }
    const i64 proceeds = i64{amount} * prices.sell;
    // RE-CHECK(logic): the original adds through its money class, which
    // moves credits above 2,000,000,000 to the bank; not transcribed yet,
    // so the sum is only clamped here [orig 28ec:0199]
    empire.money = clamp_to_i32(i64{empire.money} + proceeds);
    // RE-CHECK(formula): the treasury's share of a sale was not observed
    // (sales under 1000 credits move it by 0) [orig 512e:018b]
    galaxy.coordinator_treasury =
        clamp_to_i32(std::max<i64>(i64{galaxy.coordinator_treasury} - proceeds / 1000, 0));
    empire.food -= amount;
    galaxy.food_market = clamp_to_i32(i64{galaxy.food_market} + amount);
    return {};
}

// 512e:0c2a..0e16, verified (issues #1, #2, #10, #11).
FeedingResult feed(Empire& empire, const FoodNeeds& needs, i32 to_people, i32 to_army)
{
    const i32 fed_people =
        std::clamp(to_people, 0, std::max(std::min(needs.people, empire.food), 0));
    empire.food -= fed_people;
    const i32 fed_army = std::clamp(to_army, 0, std::max(std::min(needs.army, empire.food), 0));
    empire.food -= fed_army;

    FeedingResult result;
    TurnState& state = empire.turn_state;
    if (fed_people < needs.people)
    {
        result.people_underfed = true;
        result.insurgent_strength =
            std::max(empire.population * (needs.people - fed_people) / needs.people, 0);
        state.insurgents = true;
        state.insurgent_strength = result.insurgent_strength;
    }
    if (fed_army < needs.army)
    {
        result.army_underfed = true;
        result.effectiveness_change = static_cast<i8>(-(39 * (needs.army - fed_army) / needs.army));
        state.effectiveness_change =
            std::min(state.effectiveness_change, result.effectiveness_change);
        state.army_shortfall = true;
    }
    return result;
}

} // namespace sre::core
