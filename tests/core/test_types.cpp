#include "core/types.hpp"

#include <catch2/catch_test_macros.hpp>

using sre::core::as_u16;
using sre::core::wrap16;

TEST_CASE("wrap16 keeps 16-bit values", "[types]")
{
    REQUIRE(wrap16(0) == 0);
    REQUIRE(wrap16(32'767) == 32'767);
    REQUIRE(wrap16(-32'768) == -32'768);
}

TEST_CASE("wrap16 wraps like the original's 16-bit arithmetic", "[types]")
{
    REQUIRE(wrap16(32'768) == -32'768);
    REQUIRE(wrap16(65'535) == -1);
    REQUIRE(wrap16(65'536) == 0);
    REQUIRE(wrap16(-32'769) == 32'767);
}

TEST_CASE("as_u16 rereads a negative value as unsigned", "[types]")
{
    REQUIRE(as_u16(-1) == 65'535);
    REQUIRE(as_u16(1) == 1);
}
