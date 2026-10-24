#include "store/galaxy_store.hpp"

#include "store/store_error.hpp"

#include <array>
#include <bit>
#include <concepts>
#include <cstddef>
#include <limits>
#include <string>
#include <string_view>

namespace sre::store
{

namespace
{

// Version 1: the state of the economy turn (docs/DESIGN.md, "Storage").
constexpr auto schema_v1 = R"sql(
CREATE TABLE galaxy (
    id                   INTEGER PRIMARY KEY CHECK (id = 1),
    name                 TEXT    NOT NULL,
    inflation            INTEGER NOT NULL,
    days_per_interval    INTEGER NOT NULL,
    turns_per_interval   INTEGER NOT NULL,
    protection_turns     INTEGER NOT NULL,
    galactic_tax_rate    INTEGER NOT NULL,
    planets_per_turn     INTEGER NOT NULL,
    regeneration_seconds INTEGER NOT NULL,
    started              INTEGER NOT NULL,
    last_daily           INTEGER NOT NULL,
    last_hourly          INTEGER NOT NULL,
    last_regeneration    INTEGER NOT NULL,
    food_market          INTEGER NOT NULL,
    planets_market       INTEGER NOT NULL,
    coordinator_treasury INTEGER NOT NULL,
    interest_rate        INTEGER NOT NULL
);
CREATE TABLE empire (
    slot                    INTEGER PRIMARY KEY CHECK (slot BETWEEN 0 AND 24),
    name                    TEXT    NOT NULL UNIQUE COLLATE NOCASE,
    owner                   TEXT    NOT NULL UNIQUE,
    created                 INTEGER NOT NULL,
    last_played             INTEGER NOT NULL,
    soldiers                INTEGER NOT NULL,
    fighters                INTEGER NOT NULL,
    defense_stations        INTEGER NOT NULL,
    heavy_cruisers          INTEGER NOT NULL,
    carriers                INTEGER NOT NULL,
    generals                INTEGER NOT NULL,
    light_cruisers          INTEGER NOT NULL,
    agents                  INTEGER NOT NULL,
    army_effectiveness      INTEGER NOT NULL,
    command_ship            INTEGER NOT NULL,
    score                   INTEGER NOT NULL,
    money                   INTEGER NOT NULL,
    population              INTEGER NOT NULL,
    pollution               INTEGER NOT NULL,
    food                    INTEGER NOT NULL,
    violence                INTEGER NOT NULL,
    turn                    INTEGER NOT NULL,
    turns_used              INTEGER NOT NULL,
    next_allowance          INTEGER NOT NULL,
    bank                    INTEGER NOT NULL,
    loan_payment            INTEGER NOT NULL,
    tax_rate                INTEGER NOT NULL,
    draft_rate              INTEGER NOT NULL,
    coordinator_favor       INTEGER NOT NULL,
    efficiency              INTEGER NOT NULL,
    taxable_income          INTEGER NOT NULL,
    research                INTEGER NOT NULL,
    supply_soldiers         INTEGER NOT NULL,
    supply_fighters         INTEGER NOT NULL,
    supply_defense_stations INTEGER NOT NULL,
    supply_heavy_cruisers   INTEGER NOT NULL,
    supply_carriers         INTEGER NOT NULL,
    supply_generals         INTEGER NOT NULL,
    inactive_days_left      INTEGER NOT NULL,
    planned_civil_war       INTEGER NOT NULL,
    insurgents              INTEGER NOT NULL,
    army_shortfall          INTEGER NOT NULL,
    effectiveness_change    INTEGER NOT NULL,
    effectiveness_after_pay INTEGER NOT NULL,
    insurgent_strength      INTEGER NOT NULL,
    turn_step               INTEGER NOT NULL
);
CREATE TABLE empire_planets (
    slot               INTEGER NOT NULL REFERENCES empire (slot) ON DELETE CASCADE,
    type               INTEGER NOT NULL CHECK (type BETWEEN 0 AND 9),
    count              INTEGER NOT NULL,
    base_production    INTEGER NOT NULL,
    current_production INTEGER NOT NULL,
    civil_war_plan     INTEGER NOT NULL,
    PRIMARY KEY (slot, type)
);
CREATE TABLE rng (
    id        INTEGER PRIMARY KEY CHECK (id = 1),
    state     INTEGER NOT NULL,
    increment INTEGER NOT NULL
);
PRAGMA user_version = 1;
)sql";

// Version 2: planets bought this turn (Government Spending).
constexpr auto schema_v2 = R"sql(
ALTER TABLE empire ADD COLUMN planets_bought INTEGER NOT NULL DEFAULT 0;
PRAGMA user_version = 2;
)sql";

// The scripts that bring version n - 1 to version n, for n = 1, 2, ...
constexpr std::array<const char*, 2> migrations = {schema_v1, schema_v2};

constexpr std::string_view empire_columns =
    "name, owner, created, last_played, soldiers, fighters, defense_stations, heavy_cruisers, "
    "carriers, generals, light_cruisers, agents, army_effectiveness, command_ship, score, money, "
    "population, pollution, food, violence, turn, turns_used, next_allowance, bank, "
    "loan_payment, tax_rate, draft_rate, coordinator_favor, efficiency, taxable_income, "
    "research, supply_soldiers, supply_fighters, supply_defense_stations, "
    "supply_heavy_cruisers, supply_carriers, supply_generals, inactive_days_left, "
    "planned_civil_war, insurgents, army_shortfall, effectiveness_change, "
    "effectiveness_after_pay, insurgent_strength, turn_step, planets_bought";

constexpr std::string_view galaxy_columns =
    "name, inflation, days_per_interval, turns_per_interval, protection_turns, "
    "galactic_tax_rate, planets_per_turn, regeneration_seconds, started, last_daily, "
    "last_hourly, last_regeneration, food_market, planets_market, coordinator_treasury, "
    "interest_rate";

// "?first, ?first+1, ..." for count values.
std::string placeholders(i32 first, i32 count)
{
    std::string text;
    for (i32 i = 0; i < count; ++i)
    {
        text += (i == 0 ? "?" : ", ?") + std::to_string(first + i);
    }
    return text;
}

i32 column_count(std::string_view columns)
{
    i32 count = 1;
    for (const char c : columns)
    {
        count += c == ',' ? 1 : 0;
    }
    return count;
}

// "a = excluded.a, b = excluded.b, ..." for an upsert.
std::string update_list(std::string_view columns)
{
    std::string text;
    std::size_t start = 0;
    while (start < columns.size())
    {
        std::size_t end = columns.find(',', start);
        end = end == std::string_view::npos ? columns.size() : end;
        std::string_view column = columns.substr(start, end - start);
        while (!column.empty() && column.front() == ' ')
        {
            column.remove_prefix(1);
        }
        text +=
            (text.empty() ? "" : ", ") + std::string(column) + " = excluded." + std::string(column);
        start = end + 1;
    }
    return text;
}

// INSERT that updates the row with the same key instead of replacing it
// (a REPLACE would delete a row whose other unique column clashes).
std::string upsert(std::string_view table, std::string_view key, std::string_view columns,
                   std::string_view key_values, i32 first_value)
{
    return "INSERT INTO " + std::string(table) + " (" + std::string(key) + ", " +
           std::string(columns) + ") VALUES (" + std::string(key_values) + ", " +
           placeholders(first_value, column_count(columns)) + ") ON CONFLICT (" + std::string(key) +
           ") DO UPDATE SET " + update_list(columns);
}

// Binds values in order and keeps the first error.
class Binder
{
public:
    explicit Binder(Statement& statement) : target(&statement)
    {
    }

    Binder& add(i64 value)
    {
        keep(target->bind(index++, value));
        return *this;
    }

    Binder& add(std::string_view text)
    {
        keep(target->bind(index++, text));
        return *this;
    }

    [[nodiscard]] std::error_code error() const
    {
        return first_error;
    }

private:
    void keep(std::error_code error)
    {
        if (error && !first_error)
        {
            first_error = error;
        }
    }

    Statement* target = nullptr;
    i32 index = 1;
    std::error_code first_error;
};

// Reads the columns of a row in order, checking each fits its field.
class RowReader
{
public:
    explicit RowReader(const Statement& statement) : source(&statement)
    {
    }

    template <std::integral T>
    T next()
    {
        const i64 value = source->column_i64(index++);
        if (value < std::numeric_limits<T>::min() || value > std::numeric_limits<T>::max())
        {
            out_of_range = true;
            return T{};
        }
        return static_cast<T>(value);
    }

    bool next_bool()
    {
        return next<i64>() != 0;
    }

    std::string next_text()
    {
        return source->column_text(index++);
    }

    // A value that fits its type but not its field.
    void reject()
    {
        out_of_range = true;
    }

    [[nodiscard]] bool valid() const
    {
        return !out_of_range;
    }

private:
    const Statement* source = nullptr;
    i32 index = 0;
    bool out_of_range = false;
};

std::error_code finish(Statement& statement)
{
    const auto row = statement.step();
    return row ? std::error_code{} : row.error();
}

// Steps a query expected to return one row; not_found when it returns none.
std::error_code first_row(Statement& statement)
{
    const auto row = statement.step();
    if (!row)
    {
        return row.error();
    }
    return row.value() ? std::error_code{} : make_error_code(StoreError::not_found);
}

Result<i64> read_user_version(Database& database)
{
    auto statement = database.prepare("PRAGMA user_version");
    if (!statement)
    {
        return statement.error();
    }
    if (const auto error = first_row(statement.value()))
    {
        return error;
    }
    return statement.value().column_i64(0);
}

void bind_empire(Binder& binder, const core::Empire& e)
{
    const core::TurnState& t = e.turn_state;
    binder.add(e.name).add(e.owner).add(e.created).add(e.last_played);
    binder.add(e.soldiers).add(e.fighters).add(e.defense_stations).add(e.heavy_cruisers);
    binder.add(e.carriers).add(e.generals).add(e.light_cruisers).add(e.agents);
    binder.add(e.army_effectiveness).add(e.command_ship).add(e.score).add(e.money);
    binder.add(e.population).add(e.pollution).add(e.food).add(e.violence).add(e.turn);
    binder.add(e.turns_used).add(e.next_allowance).add(e.bank).add(e.loan_payment);
    binder.add(e.tax_rate).add(e.draft_rate).add(e.coordinator_favor).add(e.efficiency);
    binder.add(e.taxable_income).add(e.research);
    binder.add(e.supply.soldiers).add(e.supply.fighters).add(e.supply.defense_stations);
    binder.add(e.supply.heavy_cruisers).add(e.supply.carriers).add(e.supply.generals);
    binder.add(e.inactive_days_left);
    binder.add(i64{t.planned_civil_war}).add(i64{t.insurgents}).add(i64{t.army_shortfall});
    binder.add(t.effectiveness_change).add(t.effectiveness_after_pay).add(t.insurgent_strength);
    binder.add(static_cast<i64>(e.turn_step)).add(t.planets_bought);
}

core::Empire read_empire(RowReader& row)
{
    core::Empire e;
    core::TurnState& t = e.turn_state;
    e.name = row.next_text();
    e.owner = row.next_text();
    e.created = row.next<i64>();
    e.last_played = row.next<i64>();
    e.soldiers = row.next<i32>();
    e.fighters = row.next<i32>();
    e.defense_stations = row.next<i32>();
    e.heavy_cruisers = row.next<i32>();
    e.carriers = row.next<i32>();
    e.generals = row.next<i32>();
    e.light_cruisers = row.next<i32>();
    e.agents = row.next<i32>();
    e.army_effectiveness = row.next<i8>();
    e.command_ship = row.next<i8>();
    e.score = row.next<i32>();
    e.money = row.next<i32>();
    e.population = row.next<i32>();
    e.pollution = row.next<i32>();
    e.food = row.next<i32>();
    e.violence = row.next<i16>();
    e.turn = row.next<i16>();
    e.turns_used = row.next<i16>();
    e.next_allowance = row.next<i16>();
    e.bank = row.next<i32>();
    e.loan_payment = row.next<i32>();
    e.tax_rate = row.next<i8>();
    e.draft_rate = row.next<i8>();
    e.coordinator_favor = row.next<i32>();
    e.efficiency = row.next<i32>();
    e.taxable_income = row.next<i32>();
    e.research = row.next<i32>();
    e.supply.soldiers = row.next<i8>();
    e.supply.fighters = row.next<i8>();
    e.supply.defense_stations = row.next<i8>();
    e.supply.heavy_cruisers = row.next<i8>();
    e.supply.carriers = row.next<i8>();
    e.supply.generals = row.next<i8>();
    e.inactive_days_left = row.next<i16>();
    t.planned_civil_war = row.next_bool();
    t.insurgents = row.next_bool();
    t.army_shortfall = row.next_bool();
    t.effectiveness_change = row.next<i8>();
    t.effectiveness_after_pay = row.next<i8>();
    t.insurgent_strength = row.next<i32>();
    const auto step = row.next<u8>();
    if (step > static_cast<u8>(core::TurnStep::spending))
    {
        row.reject();
    }
    e.turn_step = static_cast<core::TurnStep>(step);
    t.planets_bought = row.next<i32>();
    return e;
}

std::error_code load_planets(Database& database, i32 slot, core::Empire& empire)
{
    auto statement = database.prepare("SELECT type, count, base_production, current_production, "
                                      "civil_war_plan FROM empire_planets WHERE slot = ?1");
    if (!statement)
    {
        return statement.error();
    }
    auto& select = statement.value();
    if (const auto error = select.bind(1, i64{slot}))
    {
        return error;
    }
    while (true)
    {
        const auto row = select.step();
        if (!row)
        {
            return row.error();
        }
        if (!row.value())
        {
            return {};
        }
        RowReader reader(select);
        const auto type = reader.next<u8>();
        if (!reader.valid() || type >= core::planet_type_count)
        {
            return StoreError::value_out_of_range;
        }
        core::PlanetGroup& group = empire.planets[static_cast<core::PlanetType>(type)];
        group.count = reader.next<i32>();
        group.base_production = reader.next<i32>();
        group.current_production = reader.next<i32>();
        empire.turn_state.civil_war_plan.at(type) = reader.next<i32>();
        if (!reader.valid())
        {
            return StoreError::value_out_of_range;
        }
    }
}

std::error_code save_planets(Database& database, i32 slot, const core::Empire& empire)
{
    for (std::size_t i = 0; i < core::planet_type_count; ++i)
    {
        auto statement = database.prepare(
            upsert("empire_planets", "slot, type",
                   "count, base_production, current_production, civil_war_plan", "?1, ?2", 3));
        if (!statement)
        {
            return statement.error();
        }
        const core::PlanetGroup& group = empire.planets[core::all_planet_types.at(i)];
        Binder binder(statement.value());
        binder.add(slot).add(static_cast<i64>(i)).add(group.count).add(group.base_production);
        binder.add(group.current_production).add(empire.turn_state.civil_war_plan.at(i));
        if (binder.error())
        {
            return binder.error();
        }
        if (const auto error = finish(statement.value()))
        {
            return error;
        }
    }
    return {};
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
    for (auto next = static_cast<std::size_t>(version.value()); next < migrations.size(); ++next)
    {
        if (const auto error = database.execute(migrations.at(next)))
        {
            return error;
        }
    }
    return transaction.value().commit();
}

std::error_code save_galaxy(Database& database, const core::Galaxy& galaxy)
{
    auto statement = database.prepare(upsert("galaxy", "id", galaxy_columns, "1", 1));
    if (!statement)
    {
        return statement.error();
    }
    const core::GalaxySettings& s = galaxy.settings;
    Binder binder(statement.value());
    binder.add(galaxy.name).add(i64{s.inflation}).add(s.days_per_interval);
    binder.add(s.turns_per_interval).add(s.protection_turns).add(s.galactic_tax_rate);
    binder.add(s.planets_per_turn).add(s.regeneration_seconds).add(galaxy.started);
    binder.add(galaxy.last_daily).add(galaxy.last_hourly).add(galaxy.last_regeneration);
    binder.add(galaxy.food_market).add(galaxy.planets_market).add(galaxy.coordinator_treasury);
    binder.add(galaxy.interest_rate);
    if (binder.error())
    {
        return binder.error();
    }
    return finish(statement.value());
}

Result<core::Galaxy> load_galaxy(Database& database)
{
    auto statement =
        database.prepare("SELECT " + std::string(galaxy_columns) + " FROM galaxy WHERE id = 1");
    if (!statement)
    {
        return statement.error();
    }
    if (const auto error = first_row(statement.value()))
    {
        return error;
    }
    RowReader reader(statement.value());
    core::Galaxy galaxy;
    core::GalaxySettings& s = galaxy.settings;
    galaxy.name = reader.next_text();
    s.inflation = reader.next_bool();
    s.days_per_interval = reader.next<i16>();
    s.turns_per_interval = reader.next<i16>();
    s.protection_turns = reader.next<i16>();
    s.galactic_tax_rate = reader.next<i16>();
    s.planets_per_turn = reader.next<i32>();
    s.regeneration_seconds = reader.next<i16>();
    galaxy.started = reader.next<i64>();
    galaxy.last_daily = reader.next<i64>();
    galaxy.last_hourly = reader.next<i64>();
    galaxy.last_regeneration = reader.next<i64>();
    galaxy.food_market = reader.next<i32>();
    galaxy.planets_market = reader.next<i32>();
    galaxy.coordinator_treasury = reader.next<i32>();
    galaxy.interest_rate = reader.next<i16>();
    if (!reader.valid())
    {
        return make_error_code(StoreError::value_out_of_range);
    }
    return galaxy;
}

std::error_code save_empire(Database& database, i32 slot, const core::Empire& empire)
{
    auto statement = database.prepare(upsert("empire", "slot", empire_columns, "?1", 2));
    if (!statement)
    {
        return statement.error();
    }
    Binder binder(statement.value());
    binder.add(slot);
    bind_empire(binder, empire);
    if (binder.error())
    {
        return binder.error();
    }
    if (const auto error = finish(statement.value()))
    {
        return error;
    }
    return save_planets(database, slot, empire);
}

Result<core::Empire> load_empire(Database& database, i32 slot)
{
    auto statement =
        database.prepare("SELECT " + std::string(empire_columns) + " FROM empire WHERE slot = ?1");
    if (!statement)
    {
        return statement.error();
    }
    if (const auto error = statement.value().bind(1, i64{slot}))
    {
        return error;
    }
    if (const auto error = first_row(statement.value()))
    {
        return error;
    }
    RowReader reader(statement.value());
    core::Empire empire = read_empire(reader);
    if (!reader.valid())
    {
        return make_error_code(StoreError::value_out_of_range);
    }
    if (const auto error = load_planets(database, slot, empire))
    {
        return error;
    }
    return empire;
}

Result<std::vector<SlotEmpire>> load_empires(Database& database)
{
    auto statement = database.prepare("SELECT slot FROM empire ORDER BY slot");
    if (!statement)
    {
        return statement.error();
    }
    std::vector<i32> slots;
    while (true)
    {
        const auto row = statement.value().step();
        if (!row)
        {
            return row.error();
        }
        if (!row.value())
        {
            break;
        }
        RowReader reader(statement.value());
        slots.push_back(reader.next<i32>());
    }
    std::vector<SlotEmpire> empires;
    for (const i32 slot : slots)
    {
        auto empire = load_empire(database, slot);
        if (!empire)
        {
            return empire.error();
        }
        empires.push_back({.slot = slot, .empire = std::move(empire).value()});
    }
    return empires;
}

std::error_code delete_empire(Database& database, i32 slot)
{
    auto statement = database.prepare("DELETE FROM empire WHERE slot = ?1");
    if (!statement)
    {
        return statement.error();
    }
    if (const auto error = statement.value().bind(1, i64{slot}))
    {
        return error;
    }
    return finish(statement.value());
}

// SQLite integers are signed 64-bit: the unsigned state is stored bit for bit.
std::error_code save_rng(Database& database, const core::RngState& state)
{
    auto statement = database.prepare(upsert("rng", "id", "state, increment", "1", 1));
    if (!statement)
    {
        return statement.error();
    }
    Binder binder(statement.value());
    binder.add(std::bit_cast<i64>(state.state)).add(std::bit_cast<i64>(state.increment));
    if (binder.error())
    {
        return binder.error();
    }
    return finish(statement.value());
}

Result<core::RngState> load_rng(Database& database)
{
    auto statement = database.prepare("SELECT state, increment FROM rng WHERE id = 1");
    if (!statement)
    {
        return statement.error();
    }
    if (const auto error = first_row(statement.value()))
    {
        return error;
    }
    return core::RngState{.state = std::bit_cast<u64>(statement.value().column_i64(0)),
                          .increment = std::bit_cast<u64>(statement.value().column_i64(1))};
}

} // namespace sre::store
