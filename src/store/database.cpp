#include "store/database.hpp"

#include "store/store_error.hpp"

#include <sqlite3.h>

#include <utility>

namespace sre::store
{

namespace
{

std::error_code sqlite_error(auto code)
{
    return {code, sqlite_category()};
}

} // namespace

void Database::Closer::operator()(sqlite3* handle) const noexcept
{
    sqlite3_close(handle);
}

Database::Database(sqlite3* handle) : connection(handle)
{
}

Result<Database> Database::open(const std::filesystem::path& path)
{
    return open_uri(path.string());
}

Result<Database> Database::open_in_memory()
{
    return open_uri(":memory:");
}

Result<Database> Database::open_uri(const std::string& name)
{
    sqlite3* handle = nullptr;
    const auto code =
        sqlite3_open_v2(name.c_str(), &handle, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nullptr);
    // sqlite3_open_v2 may return a handle even on failure; it must be closed.
    Database database(handle);
    if (code != SQLITE_OK)
    {
        return sqlite_error(code);
    }
    if (const auto error = database.execute("PRAGMA foreign_keys = ON"))
    {
        return error;
    }
    return database;
}

std::error_code Database::execute(const std::string& sql)
{
    const auto code = sqlite3_exec(connection.get(), sql.c_str(), nullptr, nullptr, nullptr);
    if (code != SQLITE_OK)
    {
        return sqlite_error(code);
    }
    return {};
}

Result<Statement> Database::prepare(std::string_view sql)
{
    sqlite3_stmt* handle = nullptr;
    const auto code = sqlite3_prepare_v2(connection.get(), sql.data(), static_cast<i32>(sql.size()),
                                         &handle, nullptr);
    Statement statement(handle);
    if (code != SQLITE_OK)
    {
        return sqlite_error(code);
    }
    return statement;
}

void Statement::Finalizer::operator()(sqlite3_stmt* handle) const noexcept
{
    sqlite3_finalize(handle);
}

Statement::Statement(sqlite3_stmt* handle) : statement(handle)
{
}

std::error_code Statement::bind(i32 index, i64 value)
{
    const auto code = sqlite3_bind_int64(statement.get(), index, value);
    if (code != SQLITE_OK)
    {
        return sqlite_error(code);
    }
    return {};
}

std::error_code Statement::bind(i32 index, std::string_view text)
{
    const auto code = sqlite3_bind_text(statement.get(), index, text.data(),
                                        static_cast<i32>(text.size()), SQLITE_TRANSIENT);
    if (code != SQLITE_OK)
    {
        return sqlite_error(code);
    }
    return {};
}

Result<bool> Statement::step()
{
    const auto code = sqlite3_step(statement.get());
    if (code == SQLITE_ROW)
    {
        return true;
    }
    if (code == SQLITE_DONE)
    {
        return false;
    }
    return sqlite_error(code);
}

i64 Statement::column_i64(i32 index) const
{
    return static_cast<i64>(sqlite3_column_int64(statement.get(), index));
}

std::string Statement::column_text(i32 index) const
{
    const auto* text = sqlite3_column_text(statement.get(), index);
    if (text == nullptr)
    {
        return {};
    }
    const auto size = static_cast<std::size_t>(sqlite3_column_bytes(statement.get(), index));
    // SQLite returns UTF-8 text as unsigned bytes.
    std::string result(size, '\0');
    for (std::size_t i = 0; i < size; ++i)
    {
        result[i] = static_cast<char>(text[i]);
    }
    return result;
}

Transaction::Transaction(Database& database) : owner(&database)
{
}

Result<Transaction> Transaction::begin(Database& database)
{
    if (const auto error = database.execute("BEGIN IMMEDIATE"))
    {
        return error;
    }
    return Transaction(database);
}

Transaction::Transaction(Transaction&& other) noexcept : owner(std::exchange(other.owner, nullptr))
{
}

Transaction& Transaction::operator=(Transaction&& other) noexcept
{
    if (this != &other)
    {
        roll_back();
        owner = std::exchange(other.owner, nullptr);
    }
    return *this;
}

Transaction::~Transaction()
{
    roll_back();
}

void Transaction::roll_back() noexcept
{
    if (owner != nullptr)
    {
        // Nothing more can be done if the rollback itself fails: SQLite
        // then rolls back when the connection closes.
        [[maybe_unused]] const auto ignored = owner->execute("ROLLBACK");
        owner = nullptr;
    }
}

std::error_code Transaction::commit()
{
    if (owner == nullptr)
    {
        return {};
    }
    if (const auto error = owner->execute("COMMIT"))
    {
        return error;
    }
    owner = nullptr;
    return {};
}

} // namespace sre::store
