#include "core/game_error.hpp"
#include "core/result.hpp"
#include "core/types.hpp"

#include <catch2/catch_test_macros.hpp>

#include <string>

using sre::core::GameError;
using sre::core::Result;

TEST_CASE("Result holds a value", "[result]")
{
    const Result<i32> result = 42;
    REQUIRE(result.has_value());
    REQUIRE(result.value() == 42);
    REQUIRE_FALSE(result.error());
}

TEST_CASE("Result holds an error", "[result]")
{
    const Result<std::string> result = make_error_code(GameError::not_enough_money);
    REQUIRE_FALSE(result.has_value());
    REQUIRE(result.error() == GameError::not_enough_money);
    REQUIRE(result.error().message() == "not enough money");
}
