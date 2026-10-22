#include "app/screens.hpp"

#include "core/turn.hpp"
#include "ui/text.hpp"

#include <algorithm>
#include <array>
#include <string>
#include <vector>

namespace sre::app
{

namespace
{

using ui::TextKey;
using ui::Value;

struct UnitNames
{
    TextKey singular;
    TextKey plural;
};

constexpr std::array<TextKey, core::planet_type_count> planet_names = {
    "planet.petroleum", "planet.education",     "planet.tourism",    "planet.food",
    "planet.research",  "planet.ore",           "planet.government", "planet.urban",
    "planet.supply",    "planet.anti_pollution"};

constexpr std::array<TextKey, 9> violence_names = {"violence.0", "violence.1", "violence.2",
                                                   "violence.3", "violence.4", "violence.5",
                                                   "violence.6", "violence.7", "violence.unknown"};

constexpr UnitNames status_soldiers{.singular = "status.soldier", .plural = "status.soldiers"};
constexpr UnitNames status_fighters{.singular = "status.fighter", .plural = "status.fighters"};
constexpr UnitNames status_stations{.singular = "status.defense_station",
                                    .plural = "status.defense_stations"};
constexpr UnitNames status_generals{.singular = "status.general", .plural = "status.generals"};
constexpr UnitNames status_heavy{.singular = "status.heavy_cruiser",
                                 .plural = "status.heavy_cruisers"};
constexpr UnitNames status_light{.singular = "status.light_cruiser",
                                 .plural = "status.light_cruisers"};
constexpr UnitNames status_carriers{.singular = "status.carrier", .plural = "status.carriers"};

constexpr UnitNames soldiers_lower{.singular = "unit.soldier", .plural = "unit.soldiers"};
constexpr UnitNames fighters_lower{.singular = "unit.fighter", .plural = "unit.fighters"};
constexpr UnitNames stations_lower{.singular = "unit.defense_station",
                                   .plural = "unit.defense_stations"};
constexpr UnitNames heavy_lower{.singular = "unit.heavy_cruiser", .plural = "unit.heavy_cruisers"};
constexpr UnitNames generals_lower{.singular = "unit.general", .plural = "unit.generals"};
constexpr UnitNames carriers_lower{.singular = "unit.carrier", .plural = "unit.carriers"};
constexpr UnitNames light_lower{.singular = "unit.light_cruiser", .plural = "unit.light_cruisers"};

constexpr std::size_t label_width = 13;

std::string render(TextKey key, std::initializer_list<Value> values)
{
    return ui::fill(ui::text(key), std::vector<Value>(values));
}

std::string unit_name(const UnitNames& names, i64 count)
{
    return std::string(ui::plural_text(names.singular, names.plural, count));
}

// "a, b, and c" with the catalog's separators.
std::string join(const std::vector<std::string>& items)
{
    std::string out;
    for (std::size_t i = 0; i < items.size(); ++i)
    {
        if (i > 0)
        {
            const bool last = i + 1 == items.size();
            out += std::string(!last               ? ui::text("list.separator")
                               : items.size() == 2 ? ui::text("list.pair")
                                                   : ui::text("list.last"));
        }
        out += items[i];
    }
    return out;
}

void label(ui::Console& console, TextKey key)
{
    std::string text(ui::text(key));
    if (text.size() < label_width)
    {
        text.append(label_width - text.size(), ' ');
    }
    console.write(text);
}

// "[Name=value]" for the Military and Planets lines.
std::string bracket(std::string_view name, i64 value, bool percent = false)
{
    return "[" + std::string(name) + "=" + Value::number(value).render() + (percent ? "%" : "") +
           "] ";
}

void military_line(ui::Console& console, const core::Empire& e)
{
    std::string line;
    const auto add = [&line](const UnitNames& names, i32 count)
    {
        if (count != 0)
        {
            line += bracket(unit_name(names, count), count);
        }
    };
    add(status_soldiers, e.soldiers);
    add(status_fighters, e.fighters);
    add(status_stations, e.defense_stations);
    add(status_generals, e.generals);
    add(status_heavy, e.heavy_cruisers);
    add(status_light, e.light_cruisers);
    add(status_carriers, e.carriers);
    line += bracket(ui::text("status.effectiveness"), e.army_effectiveness, true);
    line += "(" + render("status.net_worth", {Value::number(core::net_worth(e))}) + ")";
    label(console, "status.military");
    console.write(line + "\n");
}

void planets_line(ui::Console& console, const core::Empire& e)
{
    std::string line;
    for (std::size_t i = 0; i < core::planet_type_count; ++i)
    {
        const i32 count = e.planets.count(core::all_planet_types.at(i));
        if (count != 0)
        {
            line += bracket(ui::text(planet_names.at(i)), count);
        }
    }
    line += "(" + render("status.total", {Value::number(e.planets.total())}) + ")";
    label(console, "status.planets");
    console.write(line + "\n");
}

void protection_line(ui::Console& console, const core::Empire& e, i16 left_today)
{
    if (e.turn < -1)
    {
        console.write(ui::fill(
            ui::plural_text("status.protection_left", "status.protection_left.plural", -e.turn),
            std::vector<Value>{Value::number(-e.turn)}));
    }
    else if (e.turn == -1)
    {
        console.say("status.last_protection");
    }
    else
    {
        console.say("status.year", {Value::number(e.turn)});
    }
    console.write("  ");
    console.line("status.turns_today", {Value::number(left_today)});
}

void lost_line(ui::Console& console, i32 count, TextKey key)
{
    if (count > 0)
    {
        console.line(key, {Value::number(count)});
    }
}

} // namespace

TextKey demand_word(i16 buy_price)
{
    if (buy_price < 10)
    {
        return "market.demand.very_low";
    }
    if (buy_price < 20)
    {
        return "market.demand.low";
    }
    if (buy_price < 40)
    {
        return "market.demand.moderate";
    }
    if (buy_price < 60)
    {
        return "market.demand.medium";
    }
    return buy_price < 80 ? TextKey("market.demand.high") : TextKey("market.demand.great");
}

void show_status(ui::Console& console, const core::Empire& e, const core::Galaxy& galaxy,
                 bool during_turn)
{
    const i16 left = core::turns_left(e, galaxy);
    const i16 shown = static_cast<i16>(during_turn && left > 0 ? left - 1 : left);

    console.newline();
    console.title("status.title");
    console.write(std::string(ui::color::name) + "-*" + e.name + "*-" +
                  std::string(ui::color::normal) + "\n");
    label(console, "status.score");
    console.write(Value::number(e.score).render() + "\n");
    label(console, "status.turns");
    console.write(Value::number(shown).render() + "\n");
    label(console, "status.money");
    console.write(Value::credits(e.money).render());
    if (e.bank > 0)
    {
        console.write("   (" + render("status.bank_savings", {Value::credits(e.bank)}) + ")");
    }
    else if (e.bank < 0)
    {
        console.write("   (" + render("status.bank_loan", {Value::credits(-e.bank)}) + ")");
    }
    console.newline();
    label(console, "status.population");
    console.line("status.population_value",
                 {Value::number(e.population), Value::number(e.tax_rate)});
    label(console, "status.food");
    console.line("status.food_value", {Value::number(e.food)});
    label(console, "status.covert");
    console.line("status.covert_value", {Value::number(e.agents)});
    label(console, "status.insurgency");
    const auto level = static_cast<std::size_t>(std::clamp<i32>(e.violence, 0, 8));
    console.write(std::string(ui::color::name) + std::string(ui::text(violence_names.at(level))) +
                  std::string(ui::color::normal) + "\n");
    label(console, "status.command_ship");
    console.line("status.command_ship_value", {Value::number(e.command_ship)});
    military_line(console, e);
    planets_line(console, e);
    protection_line(console, e, shown);
    console.newline();
}

void show_production(ui::Console& console, const core::ProductionReport& r)
{
    console.newline();
    if (r.food > 0 || r.food_cut_by_pollution)
    {
        const TextKey key = r.food_cut_by_pollution ? TextKey("production.food_polluted")
                                                    : TextKey("production.food");
        console.line(key, {Value::number(r.food)});
    }
    if (r.light_cruisers > 0)
    {
        console.line("production.light_cruisers", {Value::number(r.light_cruisers)});
    }
    if (r.has_supply)
    {
        const core::SupplyOutput& s = r.supply;
        console.line("production.supply",
                     {Value::number(s.soldiers), Value::number(s.fighters),
                      Value::number(s.defense_stations), Value::number(s.heavy_cruisers),
                      Value::number(s.generals), Value::number(s.carriers),
                      Value::credits(s.credits)});
    }
    if (r.has_ore)
    {
        console.line("production.ore", {Value::credits(r.ore)});
    }
    if (r.has_tourism)
    {
        console.line("production.tourism", {Value::credits(r.tourism)});
    }
    if (r.has_urban)
    {
        console.line("production.urban", {Value::credits(r.urban)});
    }
    if (r.has_petroleum)
    {
        console.line("production.petroleum", {Value::credits(r.petroleum)});
    }
    if (r.pollution_change > 0)
    {
        console.line("production.pollution_released", {Value::number(r.pollution_change)});
    }
    else if (r.pollution_change < 0)
    {
        console.line("production.pollution_removed", {Value::number(-r.pollution_change)});
    }
    console.newline();
    console.line("production.taxes", {Value::credits(r.taxes)});
}

void show_population(ui::Console& console, const core::PopulationReport& r)
{
    console.newline();
    if (r.births > 0)
    {
        console.line("population.born", {Value::number(r.births)});
    }
    if (r.deaths > 0)
    {
        if (r.pollution_deaths > 0)
        {
            console.line("population.died_pollution",
                         {Value::number(r.deaths), Value::number(r.pollution_deaths)});
        }
        else
        {
            console.line("population.died", {Value::number(r.deaths)});
        }
    }
    if (r.immigration > 0)
    {
        console.line("population.immigrated", {Value::number(r.immigration)});
    }
    if (r.emigration > 0)
    {
        console.line("population.emigrated", {Value::number(r.emigration)});
    }
    const std::string sign = r.net_change > 0 ? "+" : "";
    console.line("population.net", {Value::word(sign + std::to_string(r.net_change))});
    if (r.love)
    {
        console.line("population.love");
    }
}

void show_civil_war(ui::Console& console, const core::CivilWarReport& r)
{
    if (r.cause == core::CivilWarCause::none)
    {
        return;
    }
    constexpr std::array<TextKey, 5> planned_sizes = {
        "civil_war.size.minor", "civil_war.size.small", "civil_war.size.large",
        "civil_war.size.major", "civil_war.size.disastrous"};
    constexpr std::array<TextKey, 3> hunger_sizes = {
        "civil_war.size.inconsequential", "civil_war.size.minor", "civil_war.size.major"};
    const bool hunger = r.cause == core::CivilWarCause::hunger;
    const auto size = static_cast<std::size_t>(r.size);
    const TextKey size_word = hunger ? hunger_sizes.at(std::min<std::size_t>(size, 2))
                                     : planned_sizes.at(std::min<std::size_t>(size, 4));

    console.newline();
    console.line("civil_war.plunge", {Value::word(hunger ? ui::text("civil_war.cause.food")
                                                         : ui::text("civil_war.cause.money")),
                                      Value::word(ui::text(size_word))});

    std::vector<std::string> planets;
    for (std::size_t i = 0; i < core::planet_type_count; ++i)
    {
        if (r.planets_lost.at(i) > 0)
        {
            planets.push_back(Value::number(r.planets_lost.at(i)).render() + " " +
                              std::string(ui::text(planet_names.at(i))));
        }
    }
    if (!planets.empty() || r.people_killed > 0)
    {
        console.line("civil_war.lose",
                     {Value::word(join(planets)), Value::number(r.planets_lost_total),
                      Value::number(r.people_killed)});
    }

    std::vector<std::string> units;
    const auto add = [&units](const UnitNames& names, i32 count)
    {
        if (count > 0)
        {
            units.push_back(Value::number(count).render() + " " + unit_name(names, count));
        }
    };
    add(soldiers_lower, r.soldiers);
    add(fighters_lower, r.fighters);
    add(stations_lower, r.defense_stations);
    add(heavy_lower, r.heavy_cruisers);
    add(generals_lower, r.generals);
    add(carriers_lower, r.carriers);
    add(light_lower, r.light_cruisers);
    if (!units.empty())
    {
        console.line("civil_war.also_lose", {Value::word(join(units))});
    }
}

void show_army_losses(ui::Console& console, const core::ArmyLosses& losses)
{
    lost_line(console, losses.soldiers, "army.troops");
    lost_line(console, losses.generals, "army.generals");
    lost_line(console, losses.fighters, "army.fighters");
    lost_line(console, losses.heavy_cruisers, "army.heavy_cruisers");
    lost_line(console, losses.light_cruisers, "army.light_cruisers");
    lost_line(console, losses.defense_stations, "army.defense_stations");
    lost_line(console, losses.carriers, "army.carriers");
}

void show_scores(ui::Console& console, std::span<const store::SlotEmpire> empires)
{
    console.newline();
    console.title("scores.title");
    console.line("scores.header");
    for (const auto& [slot, empire] : empires)
    {
        const char letter = static_cast<char>('A' + slot);
        std::string row = "(" + std::string(1, letter) + ") " + empire.name;
        if (row.size() < 40)
        {
            row.append(40 - row.size(), ' ');
        }
        console.write(row);
        console.line("scores.row",
                     {Value::number(empire.planets.total()), Value::number(empire.score),
                      Value::number(core::net_worth(empire))});
    }
}

} // namespace sre::app
