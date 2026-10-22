#pragma once

#include "core/types.hpp"
#include "ui/console.hpp"

#include <optional>
#include <string>
#include <system_error>

namespace sre::app
{

struct ResetOptions
{
    std::string name;        // empty: an unused name from the list
    std::optional<u64> seed; // empty: from the clock
};

// `sre reset`: asks the original reset questions and creates (or wipes and
// recreates) the galaxy's database.
std::error_code reset_galaxy(ui::Console& console, ui::Terminal& terminal,
                             const ResetOptions& options);

} // namespace sre::app
