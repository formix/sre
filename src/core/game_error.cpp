#include "core/game_error.hpp"

#include <string>

namespace sre::core
{

namespace
{

class GameCategory final : public std::error_category
{
public:
    [[nodiscard]] const char* name() const noexcept override
    {
        return "sre-game";
    }

    [[nodiscard]] std::string message(int condition) const override // interop: std::error_category
    {
        switch (static_cast<GameError>(condition))
        {
        case GameError::invalid_amount:
            return "invalid amount";
        case GameError::not_enough_money:
            return "not enough money";
        case GameError::not_enough_food:
            return "not enough food";
        case GameError::not_enough_in_market:
            return "not enough in the market";
        case GameError::not_enough_units:
            return "not that many to sell";
        }
        return "unknown game error";
    }
};

} // namespace

const std::error_category& game_category()
{
    static const GameCategory category;
    return category;
}

std::error_code make_error_code(GameError error)
{
    return {static_cast<int>(error), game_category()}; // interop: std::error_code
}

} // namespace sre::core
