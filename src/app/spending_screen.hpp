#pragma once

#include "core/empire.hpp"
#include "core/galaxy.hpp"
#include "ui/console.hpp"

#include <functional>
#include <system_error>

namespace sre::app
{

// Government Spending (turn step 16, 1af6:07dd): buying, selling,
// colonizing and releasing planets, the command ship. `save` is called
// after every change, so that a turn broken off keeps what was bought.
std::error_code government_spending(ui::Console& console, core::Empire& empire,
                                    core::Galaxy& galaxy, i16 turns_left, i32 petroleum_price,
                                    const std::function<std::error_code()>& save);

} // namespace sre::app
