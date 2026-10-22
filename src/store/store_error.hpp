#pragma once

#include "core/types.hpp"

#include <system_error>
#include <type_traits>

namespace sre::store
{

// Errors of the store itself; SQLite's own codes use sqlite_category().
enum class StoreError : u8
{
    not_found = 1,
    schema_too_new,
    value_out_of_range,
};

const std::error_category& store_category();
std::error_code make_error_code(StoreError error);

// An SQLite result code (SQLITE_BUSY, SQLITE_CORRUPT, ...) as an error code.
const std::error_category& sqlite_category();

} // namespace sre::store

template <>
struct std::is_error_code_enum<sre::store::StoreError> : std::true_type
{
};
