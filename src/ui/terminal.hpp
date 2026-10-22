#pragma once

#include <stdexcept>
#include <string_view>

#include <termios.h>

// The terminal (docs/DESIGN.md, "Terminal UI"): raw single-key input and
// direct ANSI output. Works on a pipe too (scripted runs, tests).
namespace sre::ui
{

// The player pressed Ctrl+C or the input ended: unwind to main, which
// restores the terminal and releases the galaxy (the turn in progress is
// not saved).
class QuitRequested : public std::runtime_error
{
public:
    QuitRequested() : std::runtime_error("quit requested")
    {
    }
};

class Terminal
{
public:
    // Puts a terminal in raw mode (no echo, no line buffering, Ctrl+C read
    // as a key); restores it on destruction.
    Terminal();
    Terminal(const Terminal&) = delete;
    Terminal& operator=(const Terminal&) = delete;
    Terminal(Terminal&&) = delete;
    Terminal& operator=(Terminal&&) = delete;
    ~Terminal();

    void write(std::string_view text);

    // Next key; throws QuitRequested on Ctrl+C or end of input.
    [[nodiscard]] char read_key() const;

    // Leaves raw mode for a while (e.g. while waiting for the galaxy lock,
    // so that Ctrl+C interrupts as usual), and back.
    void suspend_raw_mode();
    void resume_raw_mode();

private:
    bool raw = false;
    termios saved{};
};

} // namespace sre::ui
