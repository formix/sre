#pragma once

#include "core/empire.hpp"
#include "core/galaxy.hpp"
#include "core/planets.hpp"
#include "core/types.hpp"

#include <system_error>

// Government Spending, turn step 16 (docs/game/buysell.md).
namespace sre::core
{

// The items of the spending screen, in its order ([1]..[9]).
enum class Item : u8
{
    soldiers,
    fighters,
    defense_stations,
    generals,
    command_ship,
    planets,
    agents,
    heavy_cruisers,
    carriers,
};

inline constexpr std::size_t item_count = 9;

// Price of one unit (1af6:0006..0624). net_worth is passed in because the
// original computes it once for the screen.
i32 buy_price(Item item, const Empire& empire, const Galaxy& galaxy, i32 net_worth);
i32 buy_price(Item item, const Empire& empire, const Galaxy& galaxy);

// One third of the buy price (1af6:08f1); planets and the command ship are
// not sold this way (planets are released for nothing).
i32 sell_price(Item item, const Empire& empire, const Galaxy& galaxy);

// How many the empire owns (the command ship: % completed).
i32 owned(Item item, const Empire& empire);

[[nodiscard]] bool sellable(Item item);

// Most units that can be bought now: money / price, and for generals and
// covert agents the room on government planets (48cb:282f, 48cb:27c6);
// planets also by the market and the per-turn limit.
i32 max_purchase(Item item, const Empire& empire, const Galaxy& galaxy);

// Room left on government planets: each holds 300 places, a general takes 6,
// an agent 1 (48cb:27c6).
i32 government_room(const Empire& empire);

std::error_code buy(Item item, Empire& empire, const Galaxy& galaxy, i32 count);

// Planets of one type (61a6:071e): 3 points of score each, verified.
std::error_code buy_planets(Empire& empire, Galaxy& galaxy, PlanetType type, i32 count);

// Most units that can be sold: the units owned, and what keeps the money
// under 2,000,000,000 (61a6:04d2).
i32 max_sale(Item item, const Empire& empire, const Galaxy& galaxy);

std::error_code sell(Item item, Empire& empire, const Galaxy& galaxy, i32 count);

// "Release Planets" (61a6:091b): back to the market, for nothing.
std::error_code release_planets(Empire& empire, Galaxy& galaxy, PlanetType type, i32 count);

enum class CommandShipResult : u8
{
    started,
    strengthened,
    already_complete,
    cannot_afford,
};

// The command ship (61a6:0384): +5 % per purchase.
CommandShipResult buy_command_ship(Empire& empire, const Galaxy& galaxy);

// Turn step 2 (48cb:2488): once started, the ship builds itself.
void build_command_ship(Empire& empire);

} // namespace sre::core
