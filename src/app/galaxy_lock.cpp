#include "app/galaxy_lock.hpp"

#include <array>
#include <cerrno>
#include <chrono>
#include <ctime>
#include <string>
#include <system_error>
#include <utility>

#include <fcntl.h>
#include <sys/file.h>
#include <unistd.h>

namespace sre::app
{

namespace
{

struct Holder
{
    std::string login;
    std::string since; // "HH:MM"
};

std::error_code last_error()
{
    return {errno, std::generic_category()};
}

// The holder's line: "<login> <seconds since the epoch>".
Holder read_holder(i32 descriptor)
{
    std::array<char, 128> buffer{};
    const auto count = pread(descriptor, buffer.data(), buffer.size() - 1, 0);
    const std::string content(buffer.data(), count > 0 ? static_cast<std::size_t>(count) : 0);
    const auto space = content.find(' ');
    Holder holder;
    holder.login = content.substr(0, space);
    if (space != std::string::npos)
    {
        const std::time_t since = std::strtoll(content.c_str() + space + 1, nullptr, 10);
        std::tm local{};
        if (localtime_r(&since, &local) != nullptr)
        {
            std::array<char, 8> text{};
            std::strftime(text.data(), text.size(), "%H:%M", &local);
            holder.since = text.data();
        }
    }
    if (holder.login.empty())
    {
        holder.login = "?";
    }
    return holder;
}

void write_holder(i32 descriptor, std::string_view login)
{
    const auto now = std::chrono::system_clock::to_time_t(std::chrono::system_clock::now());
    const std::string line = std::string(login) + " " + std::to_string(now) + "\n";
    if (ftruncate(descriptor, 0) == 0)
    {
        // Only informative: a failed write leaves "?" for the next player.
        [[maybe_unused]] const auto written = pwrite(descriptor, line.data(), line.size(), 0);
    }
}

} // namespace

GalaxyLock::GalaxyLock(i32 file) : descriptor(file)
{
}

core::Result<GalaxyLock> GalaxyLock::acquire(const std::filesystem::path& path,
                                             std::string_view login, std::string_view galaxy,
                                             ui::Console& console, ui::Terminal& terminal)
{
    GalaxyLock lock(open(path.c_str(), O_RDWR | O_CREAT | O_CLOEXEC, 0660));
    if (lock.descriptor < 0)
    {
        return last_error();
    }
    if (flock(lock.descriptor, LOCK_EX | LOCK_NB) != 0)
    {
        if (errno != EWOULDBLOCK)
        {
            return last_error();
        }
        const Holder holder = read_holder(lock.descriptor);
        console.line("lock.busy", {ui::Value::name(holder.login), ui::Value::name(galaxy),
                                   ui::Value::word(holder.since)});
        if (!console.ask_yes_no("lock.wait", true))
        {
            return std::make_error_code(std::errc::resource_unavailable_try_again);
        }
        console.line("lock.waiting");
        // Normal terminal mode while waiting, so that Ctrl+C interrupts.
        terminal.suspend_raw_mode();
        const auto waited = flock(lock.descriptor, LOCK_EX);
        terminal.resume_raw_mode();
        if (waited != 0)
        {
            return last_error();
        }
    }
    write_holder(lock.descriptor, login);
    return lock;
}

GalaxyLock::GalaxyLock(GalaxyLock&& other) noexcept
    : descriptor(std::exchange(other.descriptor, -1))
{
}

GalaxyLock& GalaxyLock::operator=(GalaxyLock&& other) noexcept
{
    if (this != &other)
    {
        release();
        descriptor = std::exchange(other.descriptor, -1);
    }
    return *this;
}

GalaxyLock::~GalaxyLock()
{
    release();
}

void GalaxyLock::release() noexcept
{
    if (descriptor >= 0)
    {
        // Closing the file releases the flock.
        close(descriptor);
        descriptor = -1;
    }
}

} // namespace sre::app
