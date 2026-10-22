#pragma once

#include "core/empire.hpp"
#include "core/galaxy.hpp"
#include "core/rng.hpp"
#include "store/database.hpp"

#include <system_error>

// Saving and loading the core types in a galaxy database.
namespace sre::store
{

inline constexpr i64 schema_version = 1;

// Creates or upgrades the schema; refuses a database from a newer version.
std::error_code migrate(Database& database);

std::error_code save_galaxy(Database& database, const core::Galaxy& galaxy);
Result<core::Galaxy> load_galaxy(Database& database);

// slot: the empire's number in the galaxy (0..24 in the original).
std::error_code save_empire(Database& database, i32 slot, const core::Empire& empire);
Result<core::Empire> load_empire(Database& database, i32 slot);

std::error_code save_rng(Database& database, const core::RngState& state);
Result<core::RngState> load_rng(Database& database);

} // namespace sre::store
