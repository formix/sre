#include "ui/terminal.hpp"

#include "core/types.hpp"

#include <cerrno>

#include <unistd.h>

namespace sre::ui
{

namespace
{

constexpr char ctrl_c = '\x03';
constexpr char ctrl_d = '\x04';

} // namespace

Terminal::Terminal()
{
    if (isatty(STDIN_FILENO) != 0 && tcgetattr(STDIN_FILENO, &saved) == 0)
    {
        resume_raw_mode();
    }
}

Terminal::~Terminal()
{
    suspend_raw_mode();
}

void Terminal::resume_raw_mode()
{
    if (isatty(STDIN_FILENO) == 0)
    {
        return;
    }
    termios mode = saved;
    mode.c_lflag &= ~static_cast<tcflag_t>(ICANON | ECHO | ISIG);
    mode.c_iflag &= ~static_cast<tcflag_t>(IXON | ICRNL);
    mode.c_cc[VMIN] = 1;
    mode.c_cc[VTIME] = 0;
    raw = tcsetattr(STDIN_FILENO, TCSAFLUSH, &mode) == 0;
}

void Terminal::suspend_raw_mode()
{
    if (raw)
    {
        tcsetattr(STDIN_FILENO, TCSAFLUSH, &saved);
        raw = false;
    }
}

void Terminal::write(std::string_view text)
{
    while (!text.empty())
    {
        const auto written = ::write(STDOUT_FILENO, text.data(), text.size());
        if (written < 0)
        {
            if (errno == EINTR)
            {
                continue;
            }
            return; // nowhere left to report it
        }
        text.remove_prefix(static_cast<std::size_t>(written));
    }
}

char Terminal::read_key() const
{
    while (true)
    {
        char key = '\0';
        const auto count = ::read(STDIN_FILENO, &key, 1);
        if (count < 0 && errno == EINTR)
        {
            continue;
        }
        if (count <= 0 || key == ctrl_c || (raw && key == ctrl_d))
        {
            throw QuitRequested();
        }
        return key == '\r' ? '\n' : key;
    }
}

} // namespace sre::ui
