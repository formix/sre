#pragma once

#include <span>
#include <string_view>

namespace sre::app
{

// Names offered by `sre reset` without a name (data/galaxy-names.txt,
// compiled in at build time).
std::span<const std::string_view> galaxy_names();

} // namespace sre::app
