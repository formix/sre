#pragma once

#include "core/types.hpp"
#include "ui/format.hpp"
#include "ui/terminal.hpp"
#include "ui/text.hpp"

#include <initializer_list>
#include <string>
#include <string_view>

// Printing texts and asking questions, in the original's style.
namespace sre::ui
{

class Console
{
public:
    explicit Console(Terminal& terminal);

    void write(std::string_view raw);
    void newline();

    // The text of `key` filled with `values`, then a new line.
    void line(TextKey key, std::initializer_list<Value> values = {});
    // The same without the new line.
    void say(TextKey key, std::initializer_list<Value> values = {});
    void title(TextKey key);

    // "<question>?  [Y/n]" answered by one key; Enter takes the default.
    bool ask_yes_no(TextKey question, bool default_yes, std::initializer_list<Value> values = {});

    // An amount between 0 and maximum; Enter = default, ">" = maximum,
    // K/M suffixes. Asks again until the answer is valid.
    i64 ask_amount(TextKey prompt, i64 default_value, i64 maximum,
                   std::initializer_list<Value> values = {});

    // A number in [minimum, maximum] (reset questions); Enter = default.
    i64 ask_number(TextKey prompt, i64 minimum, i64 maximum, i64 default_value);

    // One of the keys in `choices` (upper case); Enter = default_choice.
    char ask_choice(TextKey prompt, std::string_view choices, char default_choice,
                    std::initializer_list<Value> values = {});

    // A line of text, at most max_length characters.
    std::string ask_text(TextKey prompt, std::size_t max_length);

    // "Press a key" pause before a screen scrolls away.
    void pause();

private:
    std::string read_line(std::size_t max_length);

    Terminal* terminal = nullptr;
};

} // namespace sre::ui
