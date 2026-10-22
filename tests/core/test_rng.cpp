#include "core/rng.hpp"

#include <catch2/catch_test_macros.hpp>

#include <array>

using sre::core::Rng;

TEST_CASE("Rng matches the PCG32 reference sequence", "[rng]")
{
    // pcg32_srandom_r(&rng, 42, 54) in pcg-c-basic's pcg32-demo.
    Rng rng(42, 54);
    const std::array<u32, 6> expected = {0xa15c02b7, 0x7b47f409, 0xba1d3330,
                                         0x83d2f293, 0xbfa4784b, 0xcbed606e};
    for (const u32 value : expected)
    {
        REQUIRE(rng.next_u32() == value);
    }
}

TEST_CASE("Rng resumes exactly from a saved state", "[rng]")
{
    Rng original(2026, 10);
    original.next_u32();
    Rng resumed(original.state());
    for (i32 i = 0; i < 100; ++i)
    {
        REQUIRE(resumed.next_u32() == original.next_u32());
    }
}

TEST_CASE("Rng::below stays in range", "[rng]")
{
    Rng rng(1, 1);
    for (i32 i = 0; i < 1000; ++i)
    {
        REQUIRE(rng.below(7) < 7);
    }
    REQUIRE(rng.below(0) == 0);
    REQUIRE(rng.below(1) == 0);
}
