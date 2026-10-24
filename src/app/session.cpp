#include "app/session.hpp"

#include "app/screens.hpp"
#include "app/spending_screen.hpp"
#include "core/civil_war.hpp"
#include "core/coordinator.hpp"
#include "core/expenses.hpp"
#include "core/food.hpp"
#include "core/maintenance.hpp"
#include "core/population.hpp"
#include "core/production.hpp"
#include "core/spending.hpp"
#include "core/turn.hpp"

#include <algorithm>
#include <cctype>
#include <stdexcept>
#include <utility>

namespace sre::app
{

namespace
{

using ui::Value;

constexpr std::size_t max_name_length = 30;
constexpr std::size_t min_name_length = 3;

bool same_name(std::string_view a, std::string_view b)
{
    return std::ranges::equal(a, b,
                              [](char x, char y)
                              {
                                  return std::tolower(static_cast<u8>(x)) ==
                                         std::tolower(static_cast<u8>(y));
                              });
}

bool has_letter(std::string_view name)
{
    return std::ranges::any_of(name,
                               [](char c)
                               {
                                   return std::isalpha(static_cast<u8>(c)) != 0;
                               });
}

} // namespace

Session::Session(ui::Console& output, store::Database& galaxy_database, std::string player_login,
                 i64 time)
    : console(&output), database(&galaxy_database), login(std::move(player_login)), now(time)
{
}

core::Empire& Session::player()
{
    if (!player_index)
    {
        throw std::logic_error("Session: no empire for this player");
    }
    return empires.at(*player_index).empire;
}

std::vector<core::Empire> Session::all_empires() const
{
    std::vector<core::Empire> list;
    list.reserve(empires.size());
    for (const auto& entry : empires)
    {
        list.push_back(entry.empire);
    }
    return list;
}

std::error_code Session::load()
{
    auto loaded_galaxy = store::load_galaxy(*database);
    if (!loaded_galaxy)
    {
        return loaded_galaxy.error();
    }
    galaxy = std::move(loaded_galaxy).value();
    auto loaded_empires = store::load_empires(*database);
    if (!loaded_empires)
    {
        return loaded_empires.error();
    }
    empires = std::move(loaded_empires).value();
    auto state = store::load_rng(*database);
    if (!state)
    {
        return state.error();
    }
    rng = core::Rng(state.value());
    player_index.reset();
    for (std::size_t i = 0; i < empires.size(); ++i)
    {
        if (empires[i].empire.owner == login)
        {
            player_index = i;
        }
    }
    return {};
}

// Saves the galaxy, the generator and the player's empire (or all of
// them) in one transaction.
std::error_code Session::save(bool all_empires_too)
{
    auto transaction = store::Transaction::begin(*database);
    if (!transaction)
    {
        return transaction.error();
    }
    if (const auto error = store::save_galaxy(*database, galaxy))
    {
        return error;
    }
    if (const auto error = store::save_rng(*database, rng.state()))
    {
        return error;
    }
    for (std::size_t i = 0; i < empires.size(); ++i)
    {
        if (all_empires_too || player_index == i)
        {
            if (const auto error =
                    store::save_empire(*database, empires[i].slot, empires[i].empire))
            {
                return error;
            }
        }
    }
    return transaction.value().commit();
}

// Inside the lock, before anything else (5680:0c52).
std::error_code Session::run_maintenance()
{
    core::regenerate_planets(galaxy, now);
    if (core::run_hourly_maintenance(galaxy, now) > 0)
    {
        console->line("maintenance.hourly");
    }
    if (!core::daily_maintenance_due(galaxy, now))
    {
        return save(false);
    }
    console->line("maintenance.daily");
    std::vector<i32> erased;
    for (auto& [slot, empire] : empires)
    {
        if (core::daily_update(empire))
        {
            erased.push_back(slot);
            const bool collapsed = empire.planets.total() == 0 || empire.population == 0;
            console->line(collapsed ? ui::TextKey("maintenance.collapsed")
                                    : ui::TextKey("maintenance.erased"),
                          {Value::name(empire.name), Value::number(core::inactive_timeout_days)});
        }
    }
    core::finish_daily_maintenance(galaxy, now);
    if (const auto error = save(true))
    {
        return error;
    }
    for (const i32 slot : erased)
    {
        if (const auto error = store::delete_empire(*database, slot))
        {
            return error;
        }
    }
    return erased.empty() ? std::error_code{} : load();
}

std::error_code Session::create_empire()
{
    console->newline();
    console->title("create.title");
    if (empires.size() >= static_cast<std::size_t>(store::max_empires))
    {
        console->line("create.full");
        return {};
    }
    while (true)
    {
        const std::string name = console->ask_text("create.prompt", max_name_length);
        if (name.empty())
        {
            console->line("create.none");
            return {};
        }
        if (!has_letter(name))
        {
            console->line("create.symbols");
            continue;
        }
        if (name.size() < min_name_length)
        {
            console->line("create.longer");
            continue;
        }
        // RE-CHECK(logic): the original also refuses names "similar" to an
        // existing one; its rule is not transcribed yet
        const auto taken = std::ranges::find_if(empires,
                                                [&name](const auto& entry)
                                                {
                                                    return same_name(entry.empire.name, name);
                                                });
        if (taken != empires.end())
        {
            console->line("create.used", {Value::name(taken->empire.name)});
            continue;
        }
        if (!console->ask_yes_no("create.confirm", true, {Value::name(name)}))
        {
            continue;
        }
        i32 slot = 0;
        while (std::ranges::any_of(empires,
                                   [slot](const auto& entry)
                                   {
                                       return entry.slot == slot;
                                   }))
        {
            ++slot;
        }
        core::Empire empire = core::make_empire(galaxy.settings, now);
        empire.name = name;
        empire.owner = login;
        empires.push_back({.slot = slot, .empire = std::move(empire)});
        player_index = empires.size() - 1;
        console->line("create.done", {Value::name(name)});
        return save(false);
    }
}

std::error_code Session::run()
{
    if (const auto error = load())
    {
        return error;
    }
    if (const auto error = run_maintenance())
    {
        return error;
    }
    console->newline();
    console->line("session.welcome", {Value::name(galaxy.name)});
    if (!player_index)
    {
        if (const auto error = create_empire())
        {
            return error;
        }
        if (!player_index)
        {
            return {};
        }
    }
    return galaxy_menu();
}

std::error_code Session::galaxy_menu()
{
    while (true)
    {
        console->newline();
        console->title("menu.galaxy");
        console->line("menu.play");
        console->line("menu.status");
        console->line("menu.scores");
        console->line("menu.quit");
        const char choice = console->ask_choice("menu.which", "458Q", '4');
        if (choice == '4')
        {
            if (const auto error = play())
            {
                return error;
            }
        }
        else if (choice == '5')
        {
            show_status(*console, player(), galaxy, false);
        }
        else if (choice == '8')
        {
            show_scores(*console, empires);
        }
        else
        {
            return {};
        }
    }
}

std::error_code Session::play()
{
    core::Empire& empire = player();
    empire.last_played = now;
    empire.inactive_days_left = core::inactive_timeout_days;
    if (!allowance_checked)
    {
        // 1e7b:0f61, once per session.
        allowance_checked = true;
        const i32 allowance = core::pay_allowance(empire, galaxy);
        if (allowance > 0)
        {
            console->line("session.allowance", {Value::credits(allowance)});
        }
        if (const auto error = save(false))
        {
            return error;
        }
    }
    while (true)
    {
        if (core::turns_left(empire, galaxy) <= 0)
        {
            console->line("session.no_turns");
            console->line("session.turns_every",
                          {Value::number(galaxy.settings.turns_per_interval),
                           Value::number(galaxy.settings.days_per_interval)});
            return {};
        }
        if (const auto error = play_turn())
        {
            return error;
        }
        if (core::turns_left(empire, galaxy) <= 0 || !console->ask_yes_no("session.continue", true))
        {
            show_scores(*console, empires);
            return {};
        }
    }
}

// One turn, the verified economy steps of docs/game/turn.md in order. The
// game is saved after each step (and each food trade), so a turn broken
// off resumes at the next session where it stopped, as in the original.
std::error_code Session::play_turn()
{
    core::Empire& empire = player();
    if (empire.turn_step == core::TurnStep::none)
    {
        core::begin_turn(empire);
        core::build_command_ship(empire); // turn step 2
        const auto others = all_empires();
        show_production(*console, core::produce(empire, core::oil_price(others), rng));
        show_status(*console, empire, galaxy, true);
        if (const auto error = finish_step(core::TurnStep::production))
        {
            return error;
        }
    }
    else
    {
        console->line("session.resume");
        show_status(*console, empire, galaxy, true);
    }

    if (empire.turn_step == core::TurnStep::production)
    {
        pay_expenses(empire);
        if (const auto error = finish_step(core::TurnStep::expenses))
        {
            return error;
        }
    }
    if (empire.turn_step == core::TurnStep::expenses)
    {
        if (const auto error = food_market(empire))
        {
            return error;
        }
        if (const auto error = finish_step(core::TurnStep::market))
        {
            return error;
        }
    }
    if (empire.turn_step == core::TurnStep::market)
    {
        feed_people(empire);
        if (const auto error = finish_step(core::TurnStep::feeding))
        {
            return error;
        }
    }
    if (empire.turn_step == core::TurnStep::feeding)
    {
        const i16 left = core::turns_left(empire, galaxy);
        if (const auto error = government_spending(*console, empire, galaxy,
                                                   static_cast<i16>(std::max(left - 1, 0)),
                                                   core::oil_price(all_empires()),
                                                   [this]
                                                   {
                                                       return save(false);
                                                   }))
        {
            return error;
        }
        if (const auto error = finish_step(core::TurnStep::spending))
        {
            return error;
        }
    }
    finish_turn(empire);
    return finish_step(core::TurnStep::none);
}

std::error_code Session::finish_step(core::TurnStep step)
{
    player().turn_step = step;
    return save(false);
}

// Population to production drift: steps without questions, except the
// Coordinator's offer after a civil war.
void Session::finish_turn(core::Empire& empire)
{
    if (core::turns_left(empire, galaxy) == 1)
    {
        console->line("session.last_turn");
    }
    show_population(*console, core::grow_population(empire, rng));
    core::update_score(empire);
    core::update_favor(empire);

    const core::CivilWarReport war = core::civil_war(empire, galaxy);
    show_civil_war(*console, war);
    if (war.aid_offered > 0 && console->ask_yes_no("civil_war.aid", true))
    {
        core::accept_aid(empire, war.aid_offered);
        console->line("civil_war.aid_received", {Value::credits(war.aid_offered)});
        console->line("civil_war.aid_luck");
    }
    show_army_losses(*console, core::apply_army_shortfall(empire));
    core::drift_production(empire);
    core::end_turn(empire);
    console->newline();
}

void Session::pay_expenses(core::Empire& empire)
{
    const core::Bill bill = core::compute_bill(empire, galaxy);
    while (true)
    {
        console->line("expenses.total",
                      {Value::credits(bill.total()), Value::credits(empire.money)});
        core::Bill paid;
        if (console->ask_yes_no("expenses.automatic", true))
        {
            paid = core::automatic_payment(bill, empire.money);
        }
        else
        {
            i32 left = std::max(empire.money, 0);
            const auto ask = [this, &left](ui::TextKey key, i32 amount, i32 maximum)
            {
                if (amount <= 0)
                {
                    return 0;
                }
                console->line(key, {Value::credits(amount)});
                const auto paid_line = static_cast<i32>(console->ask_amount(
                    "expenses.pay", std::min(amount, left), std::min(maximum, left)));
                left -= paid_line;
                return paid_line;
            };
            paid.planets = ask("expenses.planets", bill.planets, bill.planets);
            paid.loan = ask("expenses.loan", bill.loan, bill.loan);
            paid.military = ask("expenses.military", bill.military, bill.military);
            paid.violence = ask("expenses.violence", bill.violence, bill.violence);
            paid.effectiveness =
                ask("expenses.effectiveness", bill.effectiveness, bill.effectiveness * 3 / 2);
            paid.donation = ask("expenses.donation", bill.donation, left);
        }
        if (core::underpaid(bill, paid) && console->ask_yes_no("expenses.reconsider", true))
        {
            continue;
        }
        core::pay_bill(empire, galaxy, bill, paid, rng);
        return;
    }
}

std::error_code Session::food_market(core::Empire& empire)
{
    const core::FoodPrices prices = core::food_prices(galaxy, empire);
    const core::FoodNeeds needs = core::food_needs(empire);
    console->newline();
    console->line("market.welcome");
    while (true)
    {
        console->line("market.available", {Value::credits(galaxy.food_market),
                                           Value::word(ui::text(demand_word(prices.buy)))});
        console->line("market.stock", {Value::number(empire.food)});
        const char choice = console->ask_choice("market.choice", "BSC", 'C');
        if (choice == 'B')
        {
            const i32 maximum = core::max_food_purchase(galaxy, empire, prices);
            const i32 shortfall = std::clamp(needs.people + needs.army - empire.food, 0, maximum);
            const auto amount = static_cast<i32>(
                console->ask_amount("market.buy", shortfall, maximum,
                                    {Value::credits(prices.buy), Value::number(maximum)}));
            if (core::buy_food(galaxy, empire, prices, amount))
            {
                console->line("market.refused");
            }
            else if (const auto error = save(false))
            {
                return error;
            }
        }
        else if (choice == 'S')
        {
            const auto amount = static_cast<i32>(
                console->ask_amount("market.sell", 0, empire.food,
                                    {Value::credits(prices.sell), Value::number(empire.food)}));
            if (core::sell_food(galaxy, empire, prices, amount))
            {
                console->line("market.refused");
            }
            else if (const auto error = save(false))
            {
                return error;
            }
        }
        else
        {
            return {};
        }
    }
}

void Session::feed_people(core::Empire& empire)
{
    const core::FoodNeeds needs = core::food_needs(empire);
    while (true)
    {
        console->newline();
        console->line("feed.people", {Value::number(needs.people)});
        const auto to_people = static_cast<i32>(
            console->ask_amount("feed.give", std::min(needs.people, empire.food), empire.food));
        i32 to_army = 0;
        if (needs.army > 0)
        {
            const i32 left = empire.food - to_people;
            console->line("feed.army", {Value::number(needs.army)});
            to_army = static_cast<i32>(
                console->ask_amount("feed.give", std::clamp(needs.army, 0, left), left));
        }
        const bool short_of_food = to_people < needs.people || to_army < needs.army;
        if (short_of_food)
        {
            console->line("feed.warning");
            if (console->ask_yes_no("feed.reconsider", true))
            {
                continue;
            }
        }
        static_cast<void>(core::feed(empire, needs, to_people, to_army));
        return;
    }
}

} // namespace sre::app
