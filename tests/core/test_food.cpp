// The numbers come from the original game, recorded in the re-check issues
// (docs/game/verification.md): each test replays what SRE 0.994b did.
#include "core/food.hpp"
#include "core/game_error.hpp"

#include <catch2/catch_test_macros.hpp>

using namespace sre::core;

namespace
{

Empire make_empire(i32 population, i32 soldiers, i32 food, i32 money)
{
    Empire empire;
    empire.population = population;
    empire.soldiers = soldiers;
    empire.food = food;
    empire.money = money;
    return empire;
}

Galaxy make_market(i32 food_market, i32 treasury)
{
    Galaxy galaxy;
    galaxy.food_market = food_market;
    galaxy.coordinator_treasury = treasury;
    return galaxy;
}

} // namespace

TEST_CASE("food needs (issue #3)", "[food]")
{
    const FoodNeeds needs = food_needs(make_empire(304, 46, 0, 0));
    REQUIRE(needs.people == 115);
    REQUIRE(needs.army == 1);
}

TEST_CASE("food price limits", "[food]")
{
    REQUIRE(food_price(0, 0) == 85);
    REQUIRE(food_price(0, -5000) == 85);
    REQUIRE(food_price(159'999, 0) == 6);
    REQUIRE(food_price(160'000, 0) == 5);
    REQUIRE(food_price(7'000'000, 0) == 5);
}

TEST_CASE("buying food (issue #3)", "[food]")
{
    Galaxy galaxy = make_market(70'000, 9'978);
    Empire empire = make_empire(304, 46, 2'495, 124'763);

    const FoodPrices prices = food_prices(galaxy, empire);
    REQUIRE(prices.buy == 49); // 50 without the empire's own surplus of 2379
    REQUIRE(prices.sell == 24);
    REQUIRE(max_food_purchase(galaxy, empire, prices) == 2'546);

    REQUIRE_FALSE(buy_food(galaxy, empire, prices, 50));
    REQUIRE(empire.money == 122'313);
    REQUIRE(empire.food == 2'545);
    REQUIRE(galaxy.food_market == 69'950);
    REQUIRE(galaxy.coordinator_treasury == 9'980);
}

TEST_CASE("buying food, second empire (issue #9, first run)", "[food]")
{
    Galaxy galaxy = make_market(69'950, 0);
    Empire empire = make_empire(40, 0, 53, 72'521);

    const FoodPrices prices = food_prices(galaxy, empire);
    REQUIRE(prices.buy == 51);
    REQUIRE(max_food_purchase(galaxy, empire, prices) == 1'421);

    REQUIRE_FALSE(buy_food(galaxy, empire, prices, 20));
    REQUIRE(empire.money == 71'501);
    REQUIRE(empire.food == 73);
    REQUIRE(galaxy.food_market == 69'930);
    REQUIRE(galaxy.coordinator_treasury == 1);
}

TEST_CASE("selling food (issue #9, second run)", "[food]")
{
    Galaxy galaxy = make_market(69'930, 9'948);
    Empire empire = make_empire(120, 39, 2'326, 68'732);

    const FoodPrices prices = food_prices(galaxy, empire);
    REQUIRE(prices.buy == 49);
    REQUIRE(prices.sell == 24);

    REQUIRE_FALSE(sell_food(galaxy, empire, prices, 20));
    REQUIRE(empire.money == 69'212);
    REQUIRE(empire.food == 2'306);
    REQUIRE(galaxy.food_market == 69'950);
    REQUIRE(galaxy.coordinator_treasury == 9'948); // 480 / 1000 = 0
}

TEST_CASE("refused trades", "[food]")
{
    Galaxy galaxy = make_market(100, 0);
    Empire empire = make_empire(10, 0, 30, 1'000);
    const FoodPrices prices = food_prices(galaxy, empire);

    REQUIRE(buy_food(galaxy, empire, prices, -1) == GameError::invalid_amount);
    REQUIRE(buy_food(galaxy, empire, prices, 101) == GameError::not_enough_in_market);
    REQUIRE(buy_food(galaxy, empire, prices, 100) == GameError::not_enough_money);
    REQUIRE(sell_food(galaxy, empire, prices, 31) == GameError::not_enough_food);
    REQUIRE(empire.money == 1'000);
    REQUIRE(empire.food == 30);
}

TEST_CASE("starving people (issue #1)", "[food]")
{
    Empire empire = make_empire(159, 15, 102, 0);
    const FoodNeeds needs = food_needs(empire);
    REQUIRE(needs.people == 60);
    REQUIRE(needs.army == 0);

    const FeedingResult result = feed(empire, needs, 54, 0);
    REQUIRE(result.people_underfed);
    REQUIRE(result.insurgent_strength == 15);
    REQUIRE_FALSE(result.army_underfed);
    REQUIRE(empire.food == 48);
}

TEST_CASE("hungry army (issues #2, #10, #11)", "[food]")
{
    SECTION("1 of 2 megatons: -19 (issue #2)")
    {
        Empire empire = make_empire(202, 78, 2'820, 0);
        const FoodNeeds needs = food_needs(empire);
        REQUIRE(needs.people == 76);
        REQUIRE(needs.army == 2);
        const FeedingResult result = feed(empire, needs, 76, 1);
        REQUIRE_FALSE(result.people_underfed);
        REQUIRE(result.army_underfed);
        REQUIRE(result.effectiveness_change == -19);
        REQUIRE(empire.food == 2'743);
    }
    SECTION("3 of 7 megatons: -22 (issue #11)")
    {
        Empire empire = make_empire(387, 236, 3'722, 0);
        const FoodNeeds needs = food_needs(empire);
        REQUIRE(needs.people == 147);
        REQUIRE(needs.army == 7);
        REQUIRE(feed(empire, needs, 147, 3).effectiveness_change == -22);
    }
    SECTION("5 of 11 megatons: -21 (issue #10)")
    {
        Empire empire = make_empire(0, 390, 100, 0);
        const FoodNeeds needs = food_needs(empire);
        REQUIRE(needs.army == 11);
        REQUIRE(feed(empire, needs, 0, 5).effectiveness_change == -21);
    }
}

TEST_CASE("feeding is capped by the need and the stock", "[food]")
{
    Empire empire = make_empire(100, 100, 30, 0);
    const FoodNeeds needs = food_needs(empire); // 38 and 3
    const FeedingResult result = feed(empire, needs, 1'000, 1'000);
    REQUIRE(empire.food == 0);
    REQUIRE(result.people_underfed);
    REQUIRE(result.insurgent_strength == 100 * 8 / 38);
    REQUIRE(result.army_underfed);
    REQUIRE(result.effectiveness_change == -39);
}
