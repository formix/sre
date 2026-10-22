#include "ui/console.hpp"

#include <cctype>
#include <string>
#include <vector>

namespace sre::ui
{

namespace
{

constexpr char backspace = '\x08';
constexpr char delete_key = '\x7f';
constexpr char escape = '\x1b';

std::vector<Value> to_vector(std::initializer_list<Value> values)
{
    return {values.begin(), values.end()};
}

} // namespace

Console::Console(Terminal& output) : terminal(&output)
{
}

void Console::write(std::string_view raw)
{
    terminal->write(raw);
}

void Console::newline()
{
    terminal->write("\n");
}

void Console::say(TextKey key, std::initializer_list<Value> values)
{
    terminal->write(fill(text(key), to_vector(values)));
}

void Console::line(TextKey key, std::initializer_list<Value> values)
{
    say(key, values);
    newline();
}

void Console::title(TextKey key)
{
    terminal->write(std::string(color::title) + std::string(text(key)) +
                    std::string(color::normal) + "\n");
}

bool Console::ask_yes_no(TextKey question, bool default_yes, std::initializer_list<Value> values)
{
    say(question, values);
    terminal->write("?  ");
    terminal->write(default_yes ? text("ui.yes_no") : text("ui.no_yes"));
    terminal->write(" ");
    while (true)
    {
        const char key = static_cast<char>(std::toupper(static_cast<u8>(terminal->read_key())));
        bool answer = default_yes;
        if (key == 'Y')
        {
            answer = true;
        }
        else if (key == 'N')
        {
            answer = false;
        }
        else if (key != '\n')
        {
            continue;
        }
        terminal->write(std::string(color::name) +
                        std::string(answer ? text("ui.yes") : text("ui.no")) +
                        std::string(color::normal) + "\n");
        return answer;
    }
}

i64 Console::ask_amount(TextKey prompt, i64 default_value, i64 maximum,
                        std::initializer_list<Value> values)
{
    while (true)
    {
        say(prompt, values);
        terminal->write(" ");
        const std::string input = read_line(16);
        const auto amount = parse_amount(input, default_value, maximum);
        if (amount && *amount <= maximum)
        {
            return *amount;
        }
        line("ui.invalid_amount", {Value::number(maximum)});
    }
}

i64 Console::ask_number(TextKey prompt, i64 minimum, i64 maximum, i64 default_value)
{
    while (true)
    {
        say(prompt);
        terminal->write(fill(text("ui.range"),
                             std::vector<Value>{Value::number(minimum), Value::number(maximum),
                                                Value::number(default_value)}));
        terminal->write(" ");
        const std::string input = read_line(12);
        const bool negative = !input.empty() && input.front() == '-';
        const auto amount =
            parse_amount(negative ? std::string_view(input).substr(1) : std::string_view(input),
                         default_value, maximum);
        if (amount)
        {
            const i64 value = negative ? -*amount : *amount;
            if (value >= minimum && value <= maximum)
            {
                return value;
            }
        }
        line("ui.out_of_range", {Value::number(minimum), Value::number(maximum)});
    }
}

char Console::ask_choice(TextKey prompt, std::string_view choices, char default_choice,
                         std::initializer_list<Value> values)
{
    say(prompt, values);
    terminal->write("  ");
    while (true)
    {
        char key = static_cast<char>(std::toupper(static_cast<u8>(terminal->read_key())));
        if (key == '\n' || key == escape)
        {
            key = default_choice;
        }
        if (choices.find(key) != std::string_view::npos)
        {
            terminal->write(std::string(color::name) + std::string(1, key) +
                            std::string(color::normal) + "\n");
            return key;
        }
    }
}

std::string Console::ask_text(TextKey prompt, std::size_t max_length)
{
    say(prompt);
    terminal->write(" ");
    return read_line(max_length);
}

void Console::pause()
{
    say("ui.press_key");
    [[maybe_unused]] const char any_key = terminal->read_key();
    terminal->write("\r\x1b[K");
}

std::string Console::read_line(std::size_t max_length)
{
    std::string input;
    terminal->write(color::name);
    while (true)
    {
        const char key = terminal->read_key();
        if (key == '\n')
        {
            break;
        }
        if (key == backspace || key == delete_key)
        {
            if (!input.empty())
            {
                input.pop_back();
                terminal->write("\b \b");
            }
            continue;
        }
        if (std::isprint(static_cast<u8>(key)) != 0 && input.size() < max_length)
        {
            input += key;
            terminal->write(std::string_view(&input.back(), 1));
        }
    }
    terminal->write(std::string(color::normal) + "\n");
    return input;
}

} // namespace sre::ui
