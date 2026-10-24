#include "core/galaxy.hpp"
#include "store/galaxy_store.hpp"
#include "store/store_error.hpp"

#include <catch2/catch_test_macros.hpp>

#include <filesystem>

using namespace sre;

namespace
{

store::Database open_migrated()
{
    auto database = store::Database::open_in_memory();
    REQUIRE(database);
    REQUIRE_FALSE(store::migrate(database.value()));
    return std::move(database).value();
}

core::Galaxy sample_galaxy()
{
    core::GalaxySettings settings;
    settings.turns_per_interval = 7;
    settings.inflation = false;
    return core::make_galaxy("Andromedae", settings, 70'000, 100, 1'792'625'068);
}

core::Empire sample_empire()
{
    core::Empire empire = core::make_empire(core::GalaxySettings{}, 1'792'625'068);
    empire.name = "Gargantua";
    empire.owner = "player";
    empire.soldiers = 78;
    empire.money = 1'660'615;
    empire.army_effectiveness = 81;
    empire.turn_state.insurgents = true;
    empire.turn_state.effectiveness_change = -19;
    empire.turn_state.civil_war_plan.at(2) = 4;
    empire.turn_step = core::TurnStep::market;
    empire.planets[core::PlanetType::petroleum].count = 40;
    return empire;
}

// A database file removed when the test ends.
class TemporaryFile
{
public:
    TemporaryFile() : path(std::filesystem::temp_directory_path() / "sre-test-galaxy.db")
    {
        std::filesystem::remove(path);
    }
    TemporaryFile(const TemporaryFile&) = delete;
    TemporaryFile& operator=(const TemporaryFile&) = delete;
    ~TemporaryFile()
    {
        std::error_code ignored;
        std::filesystem::remove(path, ignored);
    }

    std::filesystem::path path;
};

} // namespace

TEST_CASE("migrate creates the schema once", "[store]")
{
    auto database = open_migrated();
    REQUIRE_FALSE(store::migrate(database));
}

TEST_CASE("migrate upgrades a version 1 galaxy", "[store]")
{
    auto database = store::Database::open_in_memory();
    REQUIRE(database);
    store::Database& db = database.value();
    // A version 1 galaxy with one empire, as written by commit 55bd287.
    REQUIRE_FALSE(store::migrate(db));
    REQUIRE_FALSE(store::save_empire(db, 0, sample_empire()));
    REQUIRE_FALSE(
        db.execute("ALTER TABLE empire DROP COLUMN planets_bought; PRAGMA user_version = 1;"));
    REQUIRE(store::load_empire(db, 0).error()); // the old schema lacks a column
    REQUIRE_FALSE(store::migrate(db));
    const auto empire = store::load_empire(db, 0);
    REQUIRE(empire);
    REQUIRE(empire.value().name == "Gargantua");
    REQUIRE(empire.value().turn_state.planets_bought == 0);
}

TEST_CASE("migrate refuses a newer schema", "[store]")
{
    auto database = store::Database::open_in_memory();
    REQUIRE(database);
    REQUIRE_FALSE(database.value().execute("PRAGMA user_version = 99"));
    REQUIRE(store::migrate(database.value()) == store::StoreError::schema_too_new);
}

TEST_CASE("galaxy round trip", "[store]")
{
    auto database = open_migrated();
    REQUIRE(store::load_galaxy(database).error() == store::StoreError::not_found);

    REQUIRE_FALSE(store::save_galaxy(database, sample_galaxy()));
    const auto galaxy = store::load_galaxy(database);
    REQUIRE(galaxy);
    REQUIRE(galaxy.value().name == "Andromedae");
    REQUIRE(galaxy.value().settings.turns_per_interval == 7);
    REQUIRE_FALSE(galaxy.value().settings.inflation);
    REQUIRE(galaxy.value().food_market == 70'000);
    REQUIRE(galaxy.value().coordinator_treasury == 10'000);
    REQUIRE(galaxy.value().last_daily == 1'792'625'068);
}

TEST_CASE("empire round trip", "[store]")
{
    auto database = open_migrated();
    REQUIRE(store::load_empire(database, 1).error() == store::StoreError::not_found);

    REQUIRE_FALSE(store::save_empire(database, 1, sample_empire()));
    const auto empire = store::load_empire(database, 1);
    REQUIRE(empire);
    const core::Empire& e = empire.value();
    REQUIRE(e.name == "Gargantua");
    REQUIRE(e.owner == "player");
    REQUIRE(e.soldiers == 78);
    REQUIRE(e.money == 1'660'615);
    REQUIRE(e.army_effectiveness == 81);
    REQUIRE(e.turn == -20);
    REQUIRE(e.turn_state.insurgents);
    REQUIRE(e.turn_state.effectiveness_change == -19);
    REQUIRE(e.turn_state.civil_war_plan.at(2) == 4);
    REQUIRE(e.turn_step == core::TurnStep::market);
    REQUIRE(e.planets.count(core::PlanetType::petroleum) == 40);
    REQUIRE(e.planets[core::PlanetType::tourism].current_production == 3'100);
    REQUIRE(e.planets.total() == 67);
}

TEST_CASE("empires are listed by slot and deleted with their planets", "[store]")
{
    auto database = open_migrated();
    core::Empire second = sample_empire();
    second.name = "Second";
    second.owner = "other";
    REQUIRE_FALSE(store::save_empire(database, 3, second));
    REQUIRE_FALSE(store::save_empire(database, 0, sample_empire()));

    const auto empires = store::load_empires(database);
    REQUIRE(empires);
    REQUIRE(empires.value().size() == 2);
    REQUIRE(empires.value().at(0).slot == 0);
    REQUIRE(empires.value().at(1).empire.name == "Second");

    REQUIRE_FALSE(store::delete_empire(database, 3));
    REQUIRE(store::load_empires(database).value().size() == 1);
    auto orphans = database.prepare("SELECT COUNT(*) FROM empire_planets WHERE slot = 3");
    REQUIRE(orphans);
    REQUIRE(orphans.value().step().value());
    REQUIRE(orphans.value().column_i64(0) == 0);
    // Planets need an empire (foreign keys are on).
    REQUIRE(database.execute("INSERT INTO empire_planets VALUES (5, 0, 0, 0, 0, 0)"));
}

TEST_CASE("empire names are unique, ignoring case", "[store]")
{
    auto database = open_migrated();
    REQUIRE_FALSE(store::save_empire(database, 0, sample_empire()));
    core::Empire copy = sample_empire();
    copy.name = "GARGANTUA";
    copy.owner = "someone else";
    REQUIRE(store::save_empire(database, 1, copy));
    REQUIRE(store::load_empires(database).value().size() == 1);
    REQUIRE(store::load_empire(database, 0).value().name == "Gargantua");
}

TEST_CASE("an out-of-range stored value is reported", "[store]")
{
    auto database = open_migrated();
    REQUIRE_FALSE(store::save_empire(database, 2, sample_empire()));
    REQUIRE_FALSE(database.execute("UPDATE empire SET money = 3000000000 WHERE slot = 2"));
    REQUIRE(store::load_empire(database, 2).error() == store::StoreError::value_out_of_range);
}

TEST_CASE("the random generator resumes from the database", "[store]")
{
    auto database = open_migrated();
    core::Rng rng(2026, 7);
    rng.next_u32();
    REQUIRE_FALSE(store::save_rng(database, rng.state()));

    const auto state = store::load_rng(database);
    REQUIRE(state);
    core::Rng resumed(state.value());
    REQUIRE(resumed.next_u32() == rng.next_u32());
}

TEST_CASE("a galaxy file keeps its data after closing", "[store]")
{
    const TemporaryFile file;
    {
        auto database = store::Database::open(file.path);
        REQUIRE(database);
        REQUIRE_FALSE(store::migrate(database.value()));
        REQUIRE_FALSE(store::save_galaxy(database.value(), sample_galaxy()));
    }
    auto database = store::Database::open(file.path);
    REQUIRE(database);
    const auto galaxy = store::load_galaxy(database.value());
    REQUIRE(galaxy);
    REQUIRE(galaxy.value().food_market == 70'000);
}

TEST_CASE("a transaction rolls back unless committed", "[store]")
{
    auto database = open_migrated();
    {
        auto transaction = store::Transaction::begin(database);
        REQUIRE(transaction);
        REQUIRE_FALSE(store::save_galaxy(database, sample_galaxy()));
    }
    REQUIRE(store::load_galaxy(database).error() == store::StoreError::not_found);
}
