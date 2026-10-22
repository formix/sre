#pragma once

#include "core/types.hpp"

#include <span>
#include <string>

namespace sre::ui
{

// Converts DOS code page 437 text (the original .ANS/.MSG/.TXT screens) to
// UTF-8. Bytes below 0x80 are kept as they are, so ANSI escape sequences
// and line ends pass through unchanged.
std::string cp437_to_utf8(std::span<const u8> bytes);

} // namespace sre::ui
