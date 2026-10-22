#include "app/reset.hpp"

#include "app/galaxy_lock.hpp"
#include "app/galaxy_names.hpp"
#include "app/paths.hpp"
#include "core/galaxy.hpp"
#include "core/rng.hpp"
#include "store/galaxy_store.hpp"

#include <algorithm>
#include <chrono>
#include <filesystem>

namespace sre::app
{

namespace
{

i64 now_seconds()
{
    return std::chrono::duration_cast<std::chrono::seconds>(
               std::chrono::system_clock::now().time_since_epoch())
        .count();
}

std::string unused_name()
{
    const auto existing = existing_galaxies();
    for (const auto name : galaxy_names())
    {
        if (std::ranges::find(existing, galaxy_slug(name)) == existing.end())
        {
            return std::string(name);
        }
    }
    return "Galaxy " + std::to_string(existing.size() + 1);
}

// The reset questions of 6923:0128, with the original's limits and
// defaults (arguments pushed as minimum, maximum, default).
struct Answers
{
    core::GalaxySettings settings;
    i32 planets_market = 100;
    i32 food_market = 70'000;
};

template <typename T>
T ask(ui::Console& console, ui::TextKey prompt, i64 minimum, i64 maximum, i64 default_value)
{
    return static_cast<T>(console.ask_number(prompt, minimum, maximum, default_value));
}

Answers ask_questions(ui::Console& console)
{
    Answers answers;
    core::GalaxySettings& s = answers.settings;
    s.inflation = console.ask_yes_no("reset.inflation", true);
    s.days_per_interval = ask<i16>(console, "reset.days", 1, 14, 1);
    s.turns_per_interval = ask<i16>(console, "reset.turns", 1, 12, 5);
    s.protection_turns = ask<i16>(console, "reset.protection", 0, 30, 20);
    s.galactic_tax_rate = ask<i16>(console, "reset.tax", 0, 100, 15);
    answers.planets_market = ask<i32>(console, "reset.planets", 0, 25'000, 100);
    s.planets_per_turn = ask<i32>(console, "reset.planet_limit", -1, 25'000, -1);
    s.regeneration_seconds = ask<i16>(console, "reset.regeneration", 1, 32'000, 60);
    answers.food_market = ask<i32>(console, "reset.food", 0, 1'000, 70) * 1000;
    return answers;
}

std::error_code create_database(const std::filesystem::path& path, const core::Galaxy& galaxy,
                                const core::RngState& rng)
{
    auto database = store::Database::open(path);
    if (!database)
    {
        return database.error();
    }
    store::Database& db = database.value();
    if (const auto error = store::migrate(db))
    {
        return error;
    }
    auto transaction = store::Transaction::begin(db);
    if (!transaction)
    {
        return transaction.error();
    }
    if (const auto error = store::save_galaxy(db, galaxy))
    {
        return error;
    }
    if (const auto error = store::save_rng(db, rng))
    {
        return error;
    }
    return transaction.value().commit();
}

} // namespace

std::error_code reset_galaxy(ui::Console& console, ui::Terminal& terminal,
                             const ResetOptions& options)
{
    const std::string name = options.name.empty() ? unused_name() : options.name;
    if (galaxy_slug(name).empty())
    {
        console.line("reset.bad_name");
        return std::make_error_code(std::errc::invalid_argument);
    }
    std::error_code error;
    std::filesystem::create_directories(data_directory() / "galaxies", error);
    if (error)
    {
        return error;
    }

    const auto login = current_login();
    auto lock = GalaxyLock::acquire(galaxy_lock_file(name), login ? login.value() : "?", name,
                                    console, terminal);
    if (!lock)
    {
        return lock.error();
    }

    const auto path = galaxy_database(name);
    console.title("reset.title");
    console.line("reset.galaxy", {ui::Value::name(name)});
    if (std::filesystem::exists(path))
    {
        if (!console.ask_yes_no("reset.exists", false, {ui::Value::name(name)}))
        {
            return {};
        }
    }

    const Answers answers = ask_questions(console);
    const i64 now = now_seconds();
    const u64 seed = options.seed.value_or(static_cast<u64>(now));
    const core::Rng rng(seed, 0);

    // A new file, written completely before it replaces the old galaxy.
    const auto fresh = std::filesystem::path(path).replace_extension(".new");
    std::filesystem::remove(fresh, error);
    const auto galaxy =
        core::make_galaxy(name, answers.settings, answers.food_market, answers.planets_market, now);
    if (const auto failed = create_database(fresh, galaxy, rng.state()))
    {
        std::filesystem::remove(fresh, error);
        return failed;
    }
    std::filesystem::rename(fresh, path, error);
    if (error)
    {
        return error;
    }
    console.line("reset.done");
    return {};
}

} // namespace sre::app
