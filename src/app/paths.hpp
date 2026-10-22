#pragma once

#include "core/result.hpp"

#include <filesystem>
#include <string>
#include <string_view>
#include <vector>

// Where galaxies live and who is playing (docs/DESIGN.md, "Shared data",
// "Player identity", "Galaxies").
namespace sre::app
{

// SRE_DATA_DIR, or /var/games/sre.
std::filesystem::path data_directory();

// Lowercased name, every run of other characters turned into one '-'.
std::string galaxy_slug(std::string_view name);

std::filesystem::path galaxy_database(std::string_view name);
std::filesystem::path galaxy_lock_file(std::string_view name);

// The galaxies that exist, as their file names (slugs), sorted.
std::vector<std::string> existing_galaxies();

// The Linux login of the player.
core::Result<std::string> current_login();

// May create or wipe galaxies: root for the shared directory; in a private
// directory chosen with SRE_DATA_DIR (development, tests), its owner.
bool may_reset_galaxies();

} // namespace sre::app
