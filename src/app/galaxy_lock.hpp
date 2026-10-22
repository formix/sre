#pragma once

#include "core/result.hpp"
#include "core/types.hpp"
#include "ui/console.hpp"

#include <filesystem>
#include <string>
#include <string_view>

// One player per galaxy at a time (docs/DESIGN.md, "Concurrency"), like the
// original's INUSE.SR: an exclusive flock on <galaxy>.lock, which also
// records who holds it so that the next player can be told.
namespace sre::app
{

class GalaxyLock
{
public:
    // Takes the lock; when another player holds it, shows who and since
    // when, and offers to wait for it. Fails if the player does not wait.
    static core::Result<GalaxyLock> acquire(const std::filesystem::path& path,
                                            std::string_view login, std::string_view galaxy,
                                            ui::Console& console, ui::Terminal& terminal);

    GalaxyLock(GalaxyLock&& other) noexcept;
    GalaxyLock& operator=(GalaxyLock&& other) noexcept;
    GalaxyLock(const GalaxyLock&) = delete;
    GalaxyLock& operator=(const GalaxyLock&) = delete;
    ~GalaxyLock();

private:
    explicit GalaxyLock(i32 descriptor);
    void release() noexcept;

    i32 descriptor = -1;
};

} // namespace sre::app
