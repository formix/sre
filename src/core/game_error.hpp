#pragma once

#include "core/types.hpp"

#include <system_error>
#include <type_traits>

namespace sre::core
{

// Why a player action was refused.
enum class GameError : u8
{
    invalid_amount = 1,
    not_enough_money,
    not_enough_food,
    not_enough_in_market,
    not_enough_units,
};

const std::error_category& game_category();
std::error_code make_error_code(GameError error);

} // namespace sre::core

template <>
struct std::is_error_code_enum<sre::core::GameError> : std::true_type
{
};
