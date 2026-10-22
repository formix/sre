#pragma once

#include "core/types.hpp"

#include <optional>
#include <span>
#include <string>
#include <string_view>

// Filling texts with values, in the original's colors.
namespace sre::ui
{

// ANSI colors (docs/DESIGN.md, "Terminal UI").
namespace color
{
inline constexpr std::string_view reset = "\x1b[0m";
inline constexpr std::string_view normal = "\x1b[0;37m";
inline constexpr std::string_view number = "\x1b[1;36m";
inline constexpr std::string_view name = "\x1b[1;37m";
inline constexpr std::string_view title = "\x1b[1;33m";
inline constexpr std::string_view menu_key = "\x1b[1;31m";
inline constexpr std::string_view menu_item = "\x1b[0;32m";
inline constexpr std::string_view warning = "\x1b[1;31m";
} // namespace color

// One value placed in a text; numbers and names are highlighted.
class Value
{
public:
    // Credits and large quantities: thousands separators from 10,000 up
    // ("96,404" but "2760"), as in the original's screens.
    static Value credits(i64 amount);
    // Other quantities are shown plain ("2495 megatons").
    static Value number(i64 amount);
    static Value name(std::string_view text);
    static Value word(std::string_view text);

    [[nodiscard]] std::string render() const;

private:
    Value(std::string_view highlight, std::string text);

    std::string_view highlight;
    std::string text;
};

// "96404" -> "96,404", but numbers below 10,000 stay plain ("2760"), as
// the original prints them; negative numbers keep their sign.
std::string group_thousands(i64 amount);

// Replaces {0}, {1}, ... in the pattern by the rendered values; an unknown
// placeholder is kept as it is.
std::string fill(std::string_view pattern, std::span<const Value> values);

// Parses an amount typed by the player (the original's shortcuts, text
// SCREENS/NEWPLAYE.MSG): Enter = the default, ">" = the maximum, a "K" or
// "M" suffix multiplies by 1,000 or 1,000,000. Empty when invalid.
std::optional<i64> parse_amount(std::string_view input, i64 default_value, i64 maximum);

} // namespace sre::ui
