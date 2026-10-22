#pragma once

#include <system_error>
#include <utility>
#include <variant>

namespace sre::core
{

// Either a value or the reason it could not be produced
// (cpp20-coding-rules.md, 13; std::expected needs C++23).
template <typename T>
class Result
{
public:
    Result(T value) : outcome(std::move(value))
    {
    }

    Result(std::error_code error) : outcome(error)
    {
    }

    [[nodiscard]] bool has_value() const
    {
        return std::holds_alternative<T>(outcome);
    }

    explicit operator bool() const
    {
        return has_value();
    }

    [[nodiscard]] const T& value() const&
    {
        return std::get<T>(outcome);
    }

    [[nodiscard]] T& value() &
    {
        return std::get<T>(outcome);
    }

    [[nodiscard]] T&& value() &&
    {
        return std::get<T>(std::move(outcome));
    }

    [[nodiscard]] std::error_code error() const
    {
        if (const auto* error = std::get_if<std::error_code>(&outcome))
        {
            return *error;
        }
        return {};
    }

private:
    std::variant<T, std::error_code> outcome;
};

} // namespace sre::core
