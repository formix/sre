#include "app/spending_screen.hpp"

#include "core/spending.hpp"
#include "ui/text.hpp"

#include <algorithm>
#include <array>
#include <optional>
#include <string>
#include <vector>

namespace sre::app
{

namespace
{

using core::Item;
using ui::TextKey;
using ui::Value;

struct ItemTexts
{
    Item item;
    TextKey menu_name; // "Soldiers" on the screen
    TextKey singular;  // "soldier" in sentences
    TextKey plural;    // "soldiers"
};

// The spending screen's items, keys [1]..[9].
constexpr std::array<ItemTexts, core::item_count> items = {{
    {.item = Item::soldiers,
     .menu_name = "spend.item.soldiers",
     .singular = "unit.soldier",
     .plural = "unit.soldiers"},
    {.item = Item::fighters,
     .menu_name = "spend.item.fighters",
     .singular = "unit.fighter",
     .plural = "unit.fighters"},
    {.item = Item::defense_stations,
     .menu_name = "spend.item.defense_stations",
     .singular = "unit.defense_station",
     .plural = "unit.defense_stations"},
    {.item = Item::generals,
     .menu_name = "spend.item.generals",
     .singular = "unit.general",
     .plural = "unit.generals"},
    {.item = Item::command_ship,
     .menu_name = "spend.item.command_ship",
     .singular = "unit.command_ship",
     .plural = "unit.command_ships"},
    {.item = Item::planets,
     .menu_name = "spend.item.planets",
     .singular = "unit.planet",
     .plural = "unit.planets"},
    {.item = Item::agents,
     .menu_name = "spend.item.agents",
     .singular = "unit.agent",
     .plural = "unit.agents"},
    {.item = Item::heavy_cruisers,
     .menu_name = "spend.item.heavy_cruisers",
     .singular = "unit.heavy_cruiser",
     .plural = "unit.heavy_cruisers"},
    {.item = Item::carriers,
     .menu_name = "spend.item.carriers",
     .singular = "unit.carrier",
     .plural = "unit.carriers"},
}};

// Planet types by their original letters (`PETFROGUSA`).
constexpr std::string_view planet_letters = "PETFROGUSA";
constexpr std::array<TextKey, core::planet_type_count> planet_names = {
    "planet.petroleum", "planet.education",     "planet.tourism",    "planet.food",
    "planet.research",  "planet.ore",           "planet.government", "planet.urban",
    "planet.supply",    "planet.anti_pollution"};

std::string padded(std::string_view text, std::size_t width)
{
    std::string out(text);
    if (out.size() < width)
    {
        out.append(width - out.size(), ' ');
    }
    return out;
}

// "[1] Soldiers            140        0"
void item_line(ui::Console& console, char key, TextKey name, i32 price, std::string_view owned)
{
    const std::string price_text = std::to_string(price);
    console.write(std::string(ui::color::menu_key) + "[" + std::string(1, key) + "] " +
                  std::string(ui::color::menu_item) + padded(ui::text(name), 20) +
                  std::string(ui::color::normal) +
                  std::string(8 - std::min<std::size_t>(price_text.size(), 8), ' ') +
                  Value::number(price).render() +
                  std::string(9 - std::min<std::size_t>(owned.size(), 9), ' ') +
                  Value::word(owned).render() + "\n");
}

void menu_entry(ui::Console& console, char key, TextKey name)
{
    console.write(std::string(ui::color::menu_key) + "[" + std::string(1, key) + "] " +
                  std::string(ui::color::menu_item) + std::string(ui::text(name)) +
                  std::string(ui::color::normal) + "\n");
}

std::string unit_name(const ItemTexts& texts, i64 count)
{
    return std::string(ui::plural_text(texts.singular, texts.plural, count));
}

// Asks for a planet type by its letter; empty answer (Enter) = none.
std::optional<core::PlanetType> ask_planet_type(ui::Console& console)
{
    for (std::size_t i = 0; i < core::planet_type_count; ++i)
    {
        menu_entry(console, planet_letters[i], planet_names.at(i));
    }
    const std::string choices = std::string(planet_letters) + "Q";
    const char key = console.ask_choice("planets.which", choices, 'Q');
    const auto position = planet_letters.find(key);
    if (position == std::string_view::npos)
    {
        return std::nullopt;
    }
    return core::all_planet_types.at(position);
}

std::error_code colonize(ui::Console& console, core::Empire& empire, core::Galaxy& galaxy,
                         i32 petroleum_price, const std::function<std::error_code()>& save)
{
    console.newline();
    console.title("planets.title");
    if (galaxy.planets_market <= 0)
    {
        console.line("planets.none");
        return {};
    }
    console.line("planets.available", {Value::credits(galaxy.planets_market)});
    if (galaxy.settings.planets_per_turn >= 0)
    {
        console.line("planets.per_turn", {Value::number(galaxy.settings.planets_per_turn)});
    }
    console.line("planets.earnings",
                 {Value::credits(empire.planets[core::PlanetType::ore].current_production),
                  Value::credits(empire.planets[core::PlanetType::tourism].current_production),
                  Value::credits(petroleum_price)});
    const auto type = ask_planet_type(console);
    if (!type)
    {
        return {};
    }
    const i32 most = core::max_purchase(Item::planets, empire, galaxy);
    if (most <= 0)
    {
        console.line("spend.cannot_afford", {Value::word(ui::text("unit.planets"))});
        return {};
    }
    const auto count =
        static_cast<i32>(console.ask_amount("planets.how_many", 0, most, {Value::number(most)}));
    if (count > 0 && !core::buy_planets(empire, galaxy, *type, count))
    {
        return save();
    }
    return {};
}

std::error_code release(ui::Console& console, core::Empire& empire, core::Galaxy& galaxy,
                        const std::function<std::error_code()>& save)
{
    console.newline();
    console.title("release.title");
    console.line("release.no_money");
    const auto type = ask_planet_type(console);
    if (!type)
    {
        return {};
    }
    const i32 most = empire.planets.count(*type);
    const auto count =
        static_cast<i32>(console.ask_amount("planets.how_many", 0, most, {Value::number(most)}));
    if (count > 0 && !core::release_planets(empire, galaxy, *type, count))
    {
        return save();
    }
    return {};
}

std::error_code buy_item(ui::Console& console, core::Empire& empire, core::Galaxy& galaxy,
                         const ItemTexts& texts, i32 petroleum_price,
                         const std::function<std::error_code()>& save)
{
    if (texts.item == Item::command_ship)
    {
        switch (core::buy_command_ship(empire, galaxy))
        {
        case core::CommandShipResult::already_complete:
            console.line("ship.complete");
            return {};
        case core::CommandShipResult::cannot_afford:
            console.line("ship.cannot_afford");
            return {};
        case core::CommandShipResult::started:
            console.line("ship.started");
            return save();
        case core::CommandShipResult::strengthened:
            console.line("ship.added");
            return save();
        }
        return {};
    }
    if (texts.item == Item::planets)
    {
        return colonize(console, empire, galaxy, petroleum_price, save);
    }
    if ((texts.item == Item::generals && core::government_room(empire) < 6) ||
        (texts.item == Item::agents && core::government_room(empire) < 1))
    {
        console.line(texts.item == Item::generals ? TextKey("spend.generals_room")
                                                  : TextKey("spend.agents_room"));
        return {};
    }
    if (empire.money < core::buy_price(texts.item, empire, galaxy))
    {
        console.line("spend.cannot_afford", {Value::word(unit_name(texts, 2))});
        return {};
    }
    const i32 most = core::max_purchase(texts.item, empire, galaxy);
    const auto count = static_cast<i32>(console.ask_amount(
        "spend.buy", 0, most, {Value::word(unit_name(texts, 2)), Value::number(most)}));
    if (count > 0 && !core::buy(texts.item, empire, galaxy, count))
    {
        return save();
    }
    return {};
}

std::error_code sell_screen(ui::Console& console, core::Empire& empire, core::Galaxy& galaxy,
                            const std::function<std::error_code()>& save)
{
    while (true)
    {
        console.newline();
        console.title("sell.title");
        console.line("spend.header");
        std::string keys;
        for (std::size_t i = 0; i < items.size(); ++i)
        {
            const char key = static_cast<char>('1' + i);
            if (items[i].item == Item::planets)
            {
                menu_entry(console, key, "release.title");
                keys += key;
            }
            else if (core::sellable(items[i].item))
            {
                item_line(console, key, items[i].menu_name,
                          core::sell_price(items[i].item, empire, galaxy),
                          std::to_string(core::owned(items[i].item, empire)));
                keys += key;
            }
        }
        menu_entry(console, 'B', "sell.buy");
        console.line("spend.money", {Value::credits(empire.money)});
        const char choice = console.ask_choice("spend.which", keys + "BQ", 'B');
        if (choice == 'B' || choice == 'Q')
        {
            return {};
        }
        const ItemTexts& texts = items.at(static_cast<std::size_t>(choice - '1'));
        if (texts.item == Item::planets)
        {
            if (const auto error = release(console, empire, galaxy, save))
            {
                return error;
            }
            continue;
        }
        const i32 most = core::max_sale(texts.item, empire, galaxy);
        if (core::owned(texts.item, empire) <= 0)
        {
            console.line("sell.none", {Value::word(unit_name(texts, 2))});
            continue;
        }
        const auto count = static_cast<i32>(console.ask_amount(
            "sell.how_many", 0, most, {Value::word(unit_name(texts, 2)), Value::number(most)}));
        if (count > 0 && !core::sell(texts.item, empire, galaxy, count))
        {
            if (const auto error = save())
            {
                return error;
            }
        }
    }
}

} // namespace

std::error_code government_spending(ui::Console& console, core::Empire& empire,
                                    core::Galaxy& galaxy, i16 turns_left, i32 petroleum_price,
                                    const std::function<std::error_code()>& save)
{
    while (true)
    {
        console.newline();
        console.title("spend.title");
        console.line("spend.header");
        for (std::size_t i = 0; i < items.size(); ++i)
        {
            const ItemTexts& texts = items[i];
            const i32 owned = core::owned(texts.item, empire);
            const std::string owned_text = texts.item == Item::command_ship
                                               ? std::to_string(owned) + "%"
                                               : std::to_string(owned);
            item_line(console, static_cast<char>('1' + i), texts.menu_name,
                      core::buy_price(texts.item, empire, galaxy), owned_text);
        }
        menu_entry(console, 'S', "spend.sell");
        console.line("spend.money_turns",
                     {Value::credits(empire.money), Value::number(turns_left)});
        const char choice = console.ask_choice("spend.which", "123456789SQ", 'Q');
        if (choice == 'Q')
        {
            return {};
        }
        if (choice == 'S')
        {
            if (const auto error = sell_screen(console, empire, galaxy, save))
            {
                return error;
            }
            continue;
        }
        if (const auto error =
                buy_item(console, empire, galaxy, items.at(static_cast<std::size_t>(choice - '1')),
                         petroleum_price, save))
        {
            return error;
        }
    }
}

} // namespace sre::app
