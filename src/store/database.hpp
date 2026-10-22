#pragma once

#include "core/result.hpp"
#include "core/types.hpp"

#include <filesystem>
#include <memory>
#include <string>
#include <string_view>
#include <system_error>

struct sqlite3;
struct sqlite3_stmt;

namespace sre::store
{

template <typename T>
using Result = core::Result<T>;

class Statement;

// An open SQLite database; closed when the object is destroyed.
class Database
{
public:
    static Result<Database> open(const std::filesystem::path& path);
    static Result<Database> open_in_memory();

    // Runs one or more statements that return no rows.
    std::error_code execute(const std::string& sql);

    Result<Statement> prepare(std::string_view sql);

private:
    struct Closer
    {
        void operator()(sqlite3* handle) const noexcept;
    };

    explicit Database(sqlite3* handle);
    static Result<Database> open_uri(const std::string& name);

    std::unique_ptr<sqlite3, Closer> connection;
};

// A prepared statement; finalized when the object is destroyed.
class Statement
{
public:
    std::error_code bind(i32 index, i64 value);
    std::error_code bind(i32 index, std::string_view text);

    // True when a row is available, false when the statement is done.
    Result<bool> step();

    [[nodiscard]] i64 column_i64(i32 index) const;
    [[nodiscard]] std::string column_text(i32 index) const;

private:
    friend class Database;

    struct Finalizer
    {
        void operator()(sqlite3_stmt* handle) const noexcept;
    };

    explicit Statement(sqlite3_stmt* handle);

    std::unique_ptr<sqlite3_stmt, Finalizer> statement;
};

// A transaction rolled back on destruction unless commit() succeeded.
class Transaction
{
public:
    static Result<Transaction> begin(Database& database);

    Transaction(Transaction&& other) noexcept;
    Transaction& operator=(Transaction&& other) noexcept;
    Transaction(const Transaction&) = delete;
    Transaction& operator=(const Transaction&) = delete;
    ~Transaction();

    std::error_code commit();

private:
    explicit Transaction(Database& database);
    void roll_back() noexcept;

    Database* owner = nullptr;
};

} // namespace sre::store
