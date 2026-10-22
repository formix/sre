#include "store/store_error.hpp"

#include <sqlite3.h>

#include <string>

namespace sre::store
{

namespace
{

class StoreCategory final : public std::error_category
{
public:
    [[nodiscard]] const char* name() const noexcept override
    {
        return "sre-store";
    }

    [[nodiscard]] std::string message(int condition) const override // interop: std::error_category
    {
        switch (static_cast<StoreError>(condition))
        {
        case StoreError::not_found:
            return "record not found";
        case StoreError::schema_too_new:
            return "the database was made by a newer version of sre";
        case StoreError::value_out_of_range:
            return "stored value out of range";
        }
        return "unknown store error";
    }
};

class SqliteCategory final : public std::error_category
{
public:
    [[nodiscard]] const char* name() const noexcept override
    {
        return "sqlite";
    }

    [[nodiscard]] std::string message(int condition) const override // interop: std::error_category
    {
        return sqlite3_errstr(condition);
    }
};

} // namespace

const std::error_category& store_category()
{
    static const StoreCategory category;
    return category;
}

std::error_code make_error_code(StoreError error)
{
    return {static_cast<int>(error), store_category()}; // interop: std::error_code
}

const std::error_category& sqlite_category()
{
    static const SqliteCategory category;
    return category;
}

} // namespace sre::store
