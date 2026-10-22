#include "store/galaxy_store.hpp"

#include "store/store_error.hpp"

#include <bit>
#include <initializer_list>
#include <limits>
#include <string_view>

namespace sre::store
{

namespace
{

// Version 1: the fields of the food market rules (docs/game/food.md).
constexpr auto schema_v1 = R"sql(
CREATE TABLE galaxy (
    id                   INTEGER PRIMARY KEY CHECK (id = 1),
    food_market          INTEGER NOT NULL,
    coordinator_treasury INTEGER NOT NULL
);
CREATE TABLE empire (
    slot       INTEGER PRIMARY KEY,
    name       TEXT NOT NULL,
    soldiers   INTEGER NOT NULL,
    money      INTEGER NOT NULL,
    population INTEGER NOT NULL,
    food       INTEGER NOT NULL
);
CREATE TABLE rng (
    id        INTEGER PRIMARY KEY CHECK (id = 1),
    state     INTEGER NOT NULL,
    increment INTEGER NOT NULL
);
PRAGMA user_version = 1;
)sql";

Result<i64> read_user_version(Database& database)
{
    auto statement = database.prepare("PRAGMA user_version");
    if (!statement)
    {
        return statement.error();
    }
    const auto row = statement.value().step();
    if (!row)
    {
        return row.error();
    }
    return statement.value().column_i64(0);
}

// Stored values come back as 64 bits; game fields are narrower.
Result<i32> to_i32(i64 value)
{
    if (value < std::numeric_limits<i32>::min() || value > std::numeric_limits<i32>::max())
    {
        return make_error_code(StoreError::value_out_of_range);
    }
    return static_cast<i32>(value);
}

// Runs a statement that returns no row, with its values bound in order.
std::error_code run(Database& database, std::string_view sql, std::initializer_list<i64> values)
{
    auto statement = database.prepare(sql);
    if (!statement)
    {
        return statement.error();
    }
    i32 index = 1;
    for (const i64 value : values)
    {
        if (const auto error = statement.value().bind(index, value))
        {
            return error;
        }
        ++index;
    }
    const auto row = statement.value().step();
    return row ? std::error_code{} : row.error();
}

} // namespace

std::error_code migrate(Database& database)
{
    const auto version = read_user_version(database);
    if (!version)
    {
        return version.error();
    }
    if (version.value() > schema_version)
    {
        return StoreError::schema_too_new;
    }
    if (version.value() == schema_version)
    {
        return {};
    }
    auto transaction = Transaction::begin(database);
    if (!transaction)
    {
        return transaction.error();
    }
    if (const auto error = database.execute(schema_v1))
    {
        return error;
    }
    return transaction.value().commit();
}

std::error_code save_galaxy(Database& database, const core::Galaxy& galaxy)
{
    return run(database,
               "INSERT OR REPLACE INTO galaxy (id, food_market, coordinator_treasury) "
               "VALUES (1, ?1, ?2)",
               {galaxy.food_market, galaxy.coordinator_treasury});
}

Result<core::Galaxy> load_galaxy(Database& database)
{
    auto statement = database.prepare("SELECT food_market, coordinator_treasury FROM galaxy");
    if (!statement)
    {
        return statement.error();
    }
    const auto row = statement.value().step();
    if (!row)
    {
        return row.error();
    }
    if (!row.value())
    {
        return make_error_code(StoreError::not_found);
    }
    const auto food_market = to_i32(statement.value().column_i64(0));
    const auto treasury = to_i32(statement.value().column_i64(1));
    if (!food_market || !treasury)
    {
        return make_error_code(StoreError::value_out_of_range);
    }
    return core::Galaxy{.food_market = food_market.value(),
                        .coordinator_treasury = treasury.value()};
}

std::error_code save_empire(Database& database, i32 slot, const core::Empire& empire)
{
    auto statement = database.prepare(
        "INSERT OR REPLACE INTO empire (slot, name, soldiers, money, population, food) "
        "VALUES (?1, ?2, ?3, ?4, ?5, ?6)");
    if (!statement)
    {
        return statement.error();
    }
    auto& insert = statement.value();
    for (const auto& error :
         {insert.bind(1, i64{slot}), insert.bind(2, empire.name),
          insert.bind(3, i64{empire.soldiers}), insert.bind(4, i64{empire.money}),
          insert.bind(5, i64{empire.population}), insert.bind(6, i64{empire.food})})
    {
        if (error)
        {
            return error;
        }
    }
    const auto row = insert.step();
    return row ? std::error_code{} : row.error();
}

Result<core::Empire> load_empire(Database& database, i32 slot)
{
    auto statement = database.prepare(
        "SELECT name, soldiers, money, population, food FROM empire WHERE slot = ?1");
    if (!statement)
    {
        return statement.error();
    }
    auto& select = statement.value();
    if (const auto error = select.bind(1, i64{slot}))
    {
        return error;
    }
    const auto row = select.step();
    if (!row)
    {
        return row.error();
    }
    if (!row.value())
    {
        return make_error_code(StoreError::not_found);
    }
    const auto soldiers = to_i32(select.column_i64(1));
    const auto money = to_i32(select.column_i64(2));
    const auto population = to_i32(select.column_i64(3));
    const auto food = to_i32(select.column_i64(4));
    if (!soldiers || !money || !population || !food)
    {
        return make_error_code(StoreError::value_out_of_range);
    }
    return core::Empire{.name = select.column_text(0),
                        .soldiers = soldiers.value(),
                        .money = money.value(),
                        .population = population.value(),
                        .food = food.value()};
}

// SQLite integers are signed 64-bit: the unsigned state is stored bit for bit.
std::error_code save_rng(Database& database, const core::RngState& state)
{
    return run(database, "INSERT OR REPLACE INTO rng (id, state, increment) VALUES (1, ?1, ?2)",
               {std::bit_cast<i64>(state.state), std::bit_cast<i64>(state.increment)});
}

Result<core::RngState> load_rng(Database& database)
{
    auto statement = database.prepare("SELECT state, increment FROM rng");
    if (!statement)
    {
        return statement.error();
    }
    const auto row = statement.value().step();
    if (!row)
    {
        return row.error();
    }
    if (!row.value())
    {
        return make_error_code(StoreError::not_found);
    }
    return core::RngState{.state = std::bit_cast<u64>(statement.value().column_i64(0)),
                          .increment = std::bit_cast<u64>(statement.value().column_i64(1))};
}

} // namespace sre::store
