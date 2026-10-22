#include "ui/format.hpp"

#include <cctype>
#include <limits>
#include <string>
#include <utility>

namespace sre::ui
{

Value::Value(std::string_view highlight_color, std::string value_text)
    : highlight(highlight_color), text(std::move(value_text))
{
}

Value Value::credits(i64 amount)
{
    return {color::number, group_thousands(amount)};
}

Value Value::number(i64 amount)
{
    return {color::number, std::to_string(amount)};
}

Value Value::name(std::string_view value_text)
{
    return {color::name, std::string(value_text)};
}

Value Value::word(std::string_view value_text)
{
    return {color::name, std::string(value_text)};
}

std::string Value::render() const
{
    return std::string(highlight) + text + std::string(color::normal);
}

std::string group_thousands(i64 amount)
{
    const std::string digits = std::to_string(amount < 0 ? -amount : amount);
    if (digits.size() < 5)
    {
        return std::to_string(amount);
    }
    std::string out;
    for (std::size_t i = 0; i < digits.size(); ++i)
    {
        if (i > 0 && (digits.size() - i) % 3 == 0)
        {
            out += ',';
        }
        out += digits[i];
    }
    return amount < 0 ? "-" + out : out;
}

std::string fill(std::string_view pattern, std::span<const Value> values)
{
    std::string out;
    std::size_t i = 0;
    while (i < pattern.size())
    {
        const std::size_t close = pattern.find('}', i);
        if (pattern[i] == '{' && close != std::string_view::npos && close > i + 1)
        {
            const std::string_view index = pattern.substr(i + 1, close - i - 1);
            std::size_t position = 0;
            bool digits = true;
            for (const char c : index)
            {
                digits = digits && std::isdigit(static_cast<u8>(c)) != 0;
                position = position * 10 + static_cast<std::size_t>(c - '0');
            }
            if (digits && position < values.size())
            {
                out += values[position].render();
                i = close + 1;
                continue;
            }
        }
        out += pattern[i];
        ++i;
    }
    return out;
}

std::optional<i64> parse_amount(std::string_view input, i64 default_value, i64 maximum)
{
    while (!input.empty() && input.front() == ' ')
    {
        input.remove_prefix(1);
    }
    while (!input.empty() && input.back() == ' ')
    {
        input.remove_suffix(1);
    }
    if (input.empty())
    {
        return default_value;
    }
    if (input == ">")
    {
        return maximum;
    }
    i64 multiplier = 1;
    const char suffix = static_cast<char>(std::toupper(static_cast<u8>(input.back())));
    if (suffix == 'K' || suffix == 'M')
    {
        multiplier = suffix == 'K' ? 1'000 : 1'000'000;
        input.remove_suffix(1);
    }
    if (input.empty() || input.size() > 12)
    {
        return std::nullopt;
    }
    i64 value = 0;
    for (const char c : input)
    {
        if (std::isdigit(static_cast<u8>(c)) == 0)
        {
            return std::nullopt;
        }
        value = value * 10 + (c - '0');
    }
    return value * multiplier;
}

} // namespace sre::ui
