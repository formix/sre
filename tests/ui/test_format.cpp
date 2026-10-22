#include "ui/cp437.hpp"
#include "ui/format.hpp"
#include "ui/text.hpp"

#include <catch2/catch_test_macros.hpp>

#include <array>
#include <string>
#include <vector>

using namespace sre::ui;

TEST_CASE("credits get thousands separators like the original", "[format]")
{
    REQUIRE(group_thousands(0) == "0");
    REQUIRE(group_thousands(2'760) == "2760");
    REQUIRE(group_thousands(9'999) == "9999");
    REQUIRE(group_thousands(10'488) == "10,488");
    REQUIRE(group_thousands(96'404) == "96,404");
    REQUIRE(group_thousands(1'660'615) == "1,660,615");
    REQUIRE(group_thousands(-28'507) == "-28,507");
}

TEST_CASE("fill places values and keeps unknown placeholders", "[format]")
{
    const std::vector<Value> values = {Value::number(53)};
    const std::string text = fill("{0} megatons of food grown. {1}", values);
    REQUIRE(text.find("53") != std::string::npos);
    REQUIRE(text.find("megatons of food grown. {1}") != std::string::npos);
    REQUIRE(text.starts_with(std::string(color::number)));
}

TEST_CASE("amounts use the original's shortcuts", "[format]")
{
    REQUIRE(parse_amount("", 76, 2'820) == 76);
    REQUIRE(parse_amount("  15 ", 0, 100) == 15);
    REQUIRE(parse_amount(">", 0, 2'546) == 2'546);
    REQUIRE(parse_amount("5K", 0, 0) == 5'000);
    REQUIRE(parse_amount("2m", 0, 0) == 2'000'000);
    REQUIRE_FALSE(parse_amount("-3", 0, 100));
    REQUIRE_FALSE(parse_amount("12x", 0, 100));
    REQUIRE_FALSE(parse_amount("K", 0, 100));
}

TEST_CASE("CP437 screens become UTF-8", "[cp437]")
{
    const std::array<u8, 6> bytes = {'A', 0xC9, 0xCD, 0xBB, 0x1B, 0xFE};
    REQUIRE(cp437_to_utf8(bytes) == "A╔═╗\x1b■");
}

TEST_CASE("texts fall back to the built-in English", "[text]")
{
    // The tests run in whatever locale CI has; the fallback must answer.
    REQUIRE(text("status.title").size() > 0);
    REQUIRE(text("status.title") != "status.title");
    REQUIRE(plural_text("unit.soldier", "unit.soldiers", 1) !=
            plural_text("unit.soldier", "unit.soldiers", 2));
}

TEST_CASE("the fallback table is sorted for searching", "[text]")
{
    const auto texts = fallback_texts();
    REQUIRE(texts.size() > 100);
    for (std::size_t i = 1; i < texts.size(); ++i)
    {
        REQUIRE(texts[i - 1].key < texts[i].key);
    }
}
