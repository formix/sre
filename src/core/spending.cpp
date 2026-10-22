#include "core/spending.hpp"

#include "core/game_error.hpp"

#include <algorithm>
#include <limits>

namespace sre::core
{

namespace
{

constexpr i32 money_cap = 2'000'000'000;
constexpr i32 government_places = 300;
constexpr i32 general_places = 6;

// Prices without inflation (the "Without inflation" column of buysell.md).
i32 stable_price(Item item, const Empire& e, i32 nw)
{
    switch (item)
    {
    case Item::soldiers:
        return 180 + nw / 1000;
    case Item::fighters:
        return 240 + nw / 800;
    case Item::defense_stations:
        return 320 + nw / 700;
    case Item::generals:
        return 670 + nw / 300;
    case Item::command_ship:
        return 8800 + nw / 100;
    case Item::planets:
        return 13'000 + e.planets.total() + nw / 100;
    case Item::agents:
        return 4300 + nw / 200;
    case Item::heavy_cruisers:
        return 1100 + nw / 600;
    case Item::carriers:
        return 850 + nw / 700;
    }
    return 0;
}

// Prices with inflation; verified on the screens of issues #7, #9 and #10.
i32 inflated_price(Item item, const Empire& e, i32 nw)
{
    const i32 turn = e.turn;
    const i32 planets = e.planets.total();
    switch (item)
    {
    case Item::soldiers:
        return 180 + 2 * turn + e.soldiers / 1800 + e.fighters / 12'400 + nw / 5000;
    case Item::fighters:
        return 240 + 5 * turn / 2 + e.soldiers / 7000 + e.fighters / 1690 + nw / 400;
    case Item::defense_stations:
        return 320 + 3 * turn + e.soldiers / 7500 + e.fighters / 9000 + e.defense_stations / 1460 +
               nw / 300;
    case Item::generals:
        return 670 + 14 * turn + e.soldiers / 1790 + e.generals / 170 + planets / 10;
    case Item::command_ship:
        return 5000 + e.soldiers / 850 + e.fighters / 950;
    case Item::planets:
    {
        const i32 divisor = turn < 0 ? 3 : planets < 300 ? 2 : 1;
        return ((planets + e.score / 2 + nw / 10 + std::max(turn, 0)) * 97 + 50'000) / divisor /
               10;
    }
    case Item::agents:
        return 2218 + 18 * turn + e.agents + 7 * planets + e.score / 10;
    case Item::heavy_cruisers:
        return 1100 + 7 * turn + e.fighters / 1220 + planets / 5 + e.defense_stations / 2500 +
               nw / 150;
    case Item::carriers:
        return 850 + 7 * turn + planets / 10 + nw / 100;
    }
    return 0;
}

i32* units(Item item, Empire& e)
{
    switch (item)
    {
    case Item::soldiers:
        return &e.soldiers;
    case Item::fighters:
        return &e.fighters;
    case Item::defense_stations:
        return &e.defense_stations;
    case Item::generals:
        return &e.generals;
    case Item::agents:
        return &e.agents;
    case Item::heavy_cruisers:
        return &e.heavy_cruisers;
    case Item::carriers:
        return &e.carriers;
    case Item::command_ship:
    case Item::planets:
        break;
    }
    return nullptr;
}

// Planets the per-turn limit still allows (Galaxy +0x38E, -1 = none).
i32 planets_allowed_this_turn(const Empire& empire, const Galaxy& galaxy)
{
    const i32 limit = galaxy.settings.planets_per_turn;
    if (limit < 0)
    {
        return std::numeric_limits<i32>::max();
    }
    return std::max(limit - empire.turn_state.planets_bought, 0);
}

} // namespace

i32 buy_price(Item item, const Empire& empire, const Galaxy& galaxy, i32 net_worth_value)
{
    return galaxy.settings.inflation ? inflated_price(item, empire, net_worth_value)
                                     : stable_price(item, empire, net_worth_value);
}

i32 buy_price(Item item, const Empire& empire, const Galaxy& galaxy)
{
    return buy_price(item, empire, galaxy, net_worth(empire));
}

i32 sell_price(Item item, const Empire& empire, const Galaxy& galaxy)
{
    // RE-CHECK(formula): the third is read from the code, no sale was
    // observed yet [orig 1af6:08f1]
    return buy_price(item, empire, galaxy) / 3;
}

i32 owned(Item item, const Empire& e)
{
    switch (item)
    {
    case Item::soldiers:
        return e.soldiers;
    case Item::fighters:
        return e.fighters;
    case Item::defense_stations:
        return e.defense_stations;
    case Item::generals:
        return e.generals;
    case Item::command_ship:
        return e.command_ship;
    case Item::planets:
        return e.planets.total();
    case Item::agents:
        return e.agents;
    case Item::heavy_cruisers:
        return e.heavy_cruisers;
    case Item::carriers:
        return e.carriers;
    }
    return 0;
}

bool sellable(Item item)
{
    return item != Item::command_ship && item != Item::planets;
}

i32 government_room(const Empire& empire)
{
    return empire.planets.count(PlanetType::government) * government_places -
           empire.generals * general_places - empire.agents;
}

i32 max_purchase(Item item, const Empire& empire, const Galaxy& galaxy)
{
    const i32 price = buy_price(item, empire, galaxy);
    if (price <= 0 || empire.money < price)
    {
        return 0;
    }
    i32 most = empire.money / price;
    if (item == Item::generals)
    {
        most = std::min(most, government_room(empire) / general_places);
    }
    else if (item == Item::agents)
    {
        most = std::min(most, government_room(empire));
    }
    else if (item == Item::planets)
    {
        most = std::min({most, galaxy.planets_market, planets_allowed_this_turn(empire, galaxy)});
    }
    else if (item == Item::command_ship)
    {
        most = empire.command_ship >= 100 ? 0 : 1;
    }
    return std::max(most, 0);
}

std::error_code buy(Item item, Empire& empire, const Galaxy& galaxy, i32 count)
{
    i32* stock = units(item, empire);
    if (stock == nullptr || count < 0)
    {
        return GameError::invalid_amount;
    }
    if (count > max_purchase(item, empire, galaxy))
    {
        return GameError::not_enough_money;
    }
    empire.money -= count * buy_price(item, empire, galaxy);
    *stock += count;
    return {};
}

std::error_code buy_planets(Empire& empire, Galaxy& galaxy, PlanetType type, i32 count)
{
    if (count < 0)
    {
        return GameError::invalid_amount;
    }
    if (count > max_purchase(Item::planets, empire, galaxy))
    {
        return GameError::not_enough_money;
    }
    const i32 price = buy_price(Item::planets, empire, galaxy);
    galaxy.planets_market -= count;
    empire.score += count * 3;
    empire.money -= count * price;
    empire.planets[type].count += count;
    empire.turn_state.planets_bought += count;
    return {};
}

i32 max_sale(Item item, const Empire& empire, const Galaxy& galaxy)
{
    if (!sellable(item))
    {
        return 0;
    }
    const i32 price = std::max(sell_price(item, empire, galaxy), 1);
    return std::max(std::min(owned(item, empire), (money_cap - empire.money) / price), 0);
}

std::error_code sell(Item item, Empire& empire, const Galaxy& galaxy, i32 count)
{
    i32* stock = units(item, empire);
    if (stock == nullptr || count < 0)
    {
        return GameError::invalid_amount;
    }
    if (count > max_sale(item, empire, galaxy))
    {
        return GameError::not_enough_units;
    }
    empire.money += count * sell_price(item, empire, galaxy);
    *stock -= count;
    return {};
}

std::error_code release_planets(Empire& empire, Galaxy& galaxy, PlanetType type, i32 count)
{
    if (count < 0 || count > empire.planets.count(type))
    {
        return GameError::invalid_amount;
    }
    empire.planets[type].count -= count;
    galaxy.planets_market += count;
    // RE-CHECK(field): the original lowers Empire +0x192, read here as the
    // planets bought this turn [orig 61a6:091b]
    empire.turn_state.planets_bought -= count;
    return {};
}

CommandShipResult buy_command_ship(Empire& empire, const Galaxy& galaxy)
{
    if (empire.command_ship >= 100)
    {
        return CommandShipResult::already_complete;
    }
    const i32 price = buy_price(Item::command_ship, empire, galaxy);
    if (empire.money < price)
    {
        return CommandShipResult::cannot_afford;
    }
    const bool starting = empire.command_ship == 0;
    empire.command_ship = static_cast<i8>(std::min(empire.command_ship + 5, 100));
    empire.money -= price;
    return starting ? CommandShipResult::started : CommandShipResult::strengthened;
}

void build_command_ship(Empire& empire)
{
    if (empire.command_ship <= 0)
    {
        return;
    }
    const i32 step = empire.command_ship < 90 ? 5 : empire.command_ship < 95 ? 3 : 1;
    empire.command_ship = static_cast<i8>(std::clamp(empire.command_ship + step, 0, 100));
}

} // namespace sre::core
