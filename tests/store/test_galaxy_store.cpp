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

    REQUIRE_FALSE(store::save_galaxy(database, {69'950, 9'980}));
    const auto galaxy = store::load_galaxy(database);
    REQUIRE(galaxy);
    REQUIRE(galaxy.value().food_market == 69'950);
    REQUIRE(galaxy.value().coordinator_treasury == 9'980);
}

TEST_CASE("empire round trip", "[store]")
{
    auto database = open_migrated();
    REQUIRE(store::load_empire(database, 1).error() == store::StoreError::not_found);

    const core::Empire saved{"Gargantua", 78, 1'660'615, 1'114, 3'476};
    REQUIRE_FALSE(store::save_empire(database, 1, saved));
    const auto empire = store::load_empire(database, 1);
    REQUIRE(empire);
    REQUIRE(empire.value().name == "Gargantua");
    REQUIRE(empire.value().soldiers == 78);
    REQUIRE(empire.value().money == 1'660'615);
    REQUIRE(empire.value().population == 1'114);
    REQUIRE(empire.value().food == 3'476);
}

TEST_CASE("an out-of-range stored value is reported", "[store]")
{
    auto database = open_migrated();
    REQUIRE_FALSE(database.execute("INSERT INTO empire VALUES (2, 'x', 0, 3000000000, 0, 0)"));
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
        REQUIRE_FALSE(store::save_galaxy(database.value(), {70'000, 10'000}));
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
        REQUIRE_FALSE(store::save_galaxy(database, {1, 2}));
    }
    REQUIRE(store::load_galaxy(database).error() == store::StoreError::not_found);
}
