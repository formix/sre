// Prices read on the original's Government Spending screens (re-check
// issues #7, #9 and #10); with inflation, as in that galaxy.
#include "core/game_error.hpp"
#include "core/spending.hpp"

#include <catch2/catch_test_macros.hpp>

using namespace sre::core;

namespace
{

Galaxy inflation_galaxy()
{
    Galaxy galaxy;
    galaxy.settings.inflation = true;
    galaxy.planets_market = 1000;
    return galaxy;
}

void set_total_planets(Empire& empire, i32 total)
{
    for (const auto type : all_planet_types)
    {
        empire.planets[type].count = 0;
    }
    empire.planets[PlanetType::ore].count = total;
}

} // namespace

TEST_CASE("prices of a new empire at turn -20 (issue #9)", "[spending]")
{
    const Galaxy galaxy = inflation_galaxy();
    Empire empire = make_empire(GalaxySettings{}, 0);
    empire.light_cruisers = 1;
    REQUIRE(net_worth(empire) == 274);
    REQUIRE(buy_price(Item::soldiers, empire, galaxy) == 140);
    REQUIRE(buy_price(Item::fighters, empire, galaxy) == 190);
    REQUIRE(buy_price(Item::defense_stations, empire, galaxy) == 260);
    REQUIRE(buy_price(Item::generals, empire, galaxy) == 392);
    REQUIRE(buy_price(Item::command_ship, empire, galaxy) == 5000);
    REQUIRE(buy_price(Item::planets, empire, galaxy) == 1841);
    REQUIRE(buy_price(Item::agents, empire, galaxy) == 2047);
    REQUIRE(buy_price(Item::heavy_cruisers, empire, galaxy) == 966);
    REQUIRE(buy_price(Item::carriers, empire, galaxy) == 714);
}

TEST_CASE("prices after protection (issue #7)", "[spending]")
{
    const Galaxy galaxy = inflation_galaxy();
    Empire empire = make_empire(GalaxySettings{}, 0);
    set_total_planets(empire, 168);
    empire.turn = 2;
    empire.soldiers = 698;
    empire.fighters = 521;
    empire.defense_stations = 388;
    empire.generals = 43;
    empire.heavy_cruisers = 52;
    empire.carriers = 34;
    empire.score = 605;
    // The net worth on that screen, deduced from its prices: 4340.
    constexpr i32 worth = 4340;
    REQUIRE(buy_price(Item::soldiers, empire, galaxy, worth) == 184);
    REQUIRE(buy_price(Item::fighters, empire, galaxy, worth) == 255);
    REQUIRE(buy_price(Item::defense_stations, empire, galaxy, worth) == 340);
    REQUIRE(buy_price(Item::generals, empire, galaxy, worth) == 714);
    REQUIRE(buy_price(Item::command_ship, empire, galaxy, worth) == 5000);
    REQUIRE(buy_price(Item::planets, empire, galaxy, worth) == 6894);
    REQUIRE(buy_price(Item::agents, empire, galaxy, worth) == 3490);
    REQUIRE(buy_price(Item::heavy_cruisers, empire, galaxy, worth) == 1175);
    REQUIRE(buy_price(Item::carriers, empire, galaxy, worth) == 923);
}

TEST_CASE("prices during protection (issue #10)", "[spending]")
{
    const Galaxy galaxy = inflation_galaxy();
    Empire empire = make_empire(GalaxySettings{}, 0);
    set_total_planets(empire, 168);
    empire.turn = -14;
    empire.soldiers = 390;
    empire.fighters = 285;
    empire.defense_stations = 208;
    empire.generals = 23;
    empire.score = 508;
    constexpr i32 worth = 3124; // as on the status screen
    REQUIRE(buy_price(Item::heavy_cruisers, empire, galaxy, worth) == 1055);
    REQUIRE(buy_price(Item::carriers, empire, galaxy, worth) == 799);
    REQUIRE(buy_price(Item::agents, empire, galaxy, worth) == 3192);
    REQUIRE(buy_price(Item::planets, empire, galaxy, worth) == 4039);
}

TEST_CASE("generals and agents need room on government planets", "[spending]")
{
    const Galaxy galaxy = inflation_galaxy();
    Empire empire = make_empire(GalaxySettings{}, 0); // 1 government planet
    empire.money = 100'000'000;
    REQUIRE(government_room(empire) == 300);
    REQUIRE(max_purchase(Item::generals, empire, galaxy) == 50);
    REQUIRE(max_purchase(Item::agents, empire, galaxy) == 300);
    empire.generals = 40;
    REQUIRE(max_purchase(Item::generals, empire, galaxy) == 10);
    REQUIRE(max_purchase(Item::agents, empire, galaxy) == 60);
    REQUIRE(buy(Item::generals, empire, galaxy, 11) == GameError::not_enough_money);
    REQUIRE_FALSE(buy(Item::generals, empire, galaxy, 10));
    REQUIRE(max_purchase(Item::agents, empire, galaxy) == 0);
}

TEST_CASE("buying and selling units", "[spending]")
{
    Galaxy galaxy = inflation_galaxy();
    Empire empire = make_empire(GalaxySettings{}, 0);
    empire.money = 1'400;
    REQUIRE(max_purchase(Item::soldiers, empire, galaxy) == 10); // 140 each
    REQUIRE_FALSE(buy(Item::soldiers, empire, galaxy, 10));
    REQUIRE(empire.soldiers == 10);
    REQUIRE(empire.money == 0);

    const i32 price = sell_price(Item::soldiers, empire, galaxy);
    REQUIRE(price == buy_price(Item::soldiers, empire, galaxy) / 3);
    REQUIRE(sell(Item::soldiers, empire, galaxy, 11) == GameError::not_enough_units);
    REQUIRE_FALSE(sell(Item::soldiers, empire, galaxy, 4));
    REQUIRE(empire.soldiers == 6);
    REQUIRE(empire.money == 4 * price);
    REQUIRE_FALSE(sellable(Item::planets));
}

TEST_CASE("colonizing and releasing planets", "[spending]")
{
    Galaxy galaxy = inflation_galaxy();
    galaxy.planets_market = 5;
    galaxy.settings.planets_per_turn = 3;
    Empire empire = make_empire(GalaxySettings{}, 0);
    empire.money = 1'000'000;
    REQUIRE(max_purchase(Item::planets, empire, galaxy) == 3); // per-turn limit
    REQUIRE_FALSE(buy_planets(empire, galaxy, PlanetType::supply, 2));
    REQUIRE(empire.planets.count(PlanetType::supply) == 2);
    REQUIRE(empire.score == 6); // 3 points per planet (verified)
    REQUIRE(galaxy.planets_market == 3);
    REQUIRE(max_purchase(Item::planets, empire, galaxy) == 1);

    REQUIRE_FALSE(release_planets(empire, galaxy, PlanetType::supply, 1));
    REQUIRE(galaxy.planets_market == 4);
    REQUIRE(max_purchase(Item::planets, empire, galaxy) == 2);
    REQUIRE(release_planets(empire, galaxy, PlanetType::supply, 5) == GameError::invalid_amount);
}

TEST_CASE("the command ship", "[spending]")
{
    const Galaxy galaxy = inflation_galaxy();
    Empire empire = make_empire(GalaxySettings{}, 0);
    empire.money = 4'999;
    REQUIRE(buy_command_ship(empire, galaxy) == CommandShipResult::cannot_afford);
    empire.money = 10'000;
    REQUIRE(buy_command_ship(empire, galaxy) == CommandShipResult::started);
    REQUIRE(empire.command_ship == 5);
    REQUIRE(empire.money == 5'000);

    build_command_ship(empire);
    REQUIRE(empire.command_ship == 10);
    empire.command_ship = 92;
    build_command_ship(empire);
    REQUIRE(empire.command_ship == 95);
    build_command_ship(empire);
    REQUIRE(empire.command_ship == 96);
    empire.command_ship = 100;
    REQUIRE(buy_command_ship(empire, galaxy) == CommandShipResult::already_complete);
}
