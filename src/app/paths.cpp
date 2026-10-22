#include "app/paths.hpp"

#include "core/types.hpp"

#include <algorithm>
#include <cctype>
#include <cstdlib>
#include <system_error>

#include <pwd.h>
#include <sys/stat.h>
#include <unistd.h>

namespace sre::app
{

namespace
{

const std::filesystem::path shared_data_directory = "/var/games/sre";

} // namespace

std::filesystem::path data_directory()
{
    const char* configured = std::getenv("SRE_DATA_DIR");
    if (configured != nullptr && *configured != '\0')
    {
        return configured;
    }
    return shared_data_directory;
}

std::string galaxy_slug(std::string_view name)
{
    std::string slug;
    bool pending_dash = false;
    for (const char c : name)
    {
        const auto byte = static_cast<u8>(c);
        if (std::isalnum(byte) != 0)
        {
            if (pending_dash && !slug.empty())
            {
                slug += '-';
            }
            pending_dash = false;
            slug += static_cast<char>(std::tolower(byte));
        }
        else
        {
            pending_dash = true;
        }
    }
    return slug;
}

std::filesystem::path galaxy_database(std::string_view name)
{
    return data_directory() / "galaxies" / (galaxy_slug(name) + ".db");
}

std::filesystem::path galaxy_lock_file(std::string_view name)
{
    return data_directory() / "galaxies" / (galaxy_slug(name) + ".lock");
}

std::vector<std::string> existing_galaxies()
{
    std::vector<std::string> galaxies;
    std::error_code error;
    for (const auto& entry :
         std::filesystem::directory_iterator(data_directory() / "galaxies", error))
    {
        if (entry.path().extension() == ".db")
        {
            galaxies.push_back(entry.path().stem().string());
        }
    }
    std::ranges::sort(galaxies);
    return galaxies;
}

core::Result<std::string> current_login()
{
    const passwd* entry = getpwuid(getuid());
    if (entry == nullptr || entry->pw_name == nullptr)
    {
        return std::make_error_code(std::errc::no_such_process);
    }
    return std::string(entry->pw_name);
}

bool may_reset_galaxies()
{
    if (getuid() == 0)
    {
        return true;
    }
    const char* configured = std::getenv("SRE_DATA_DIR");
    if (configured == nullptr || *configured == '\0' ||
        std::filesystem::weakly_canonical(configured) == shared_data_directory)
    {
        return false;
    }
    struct stat info{};
    return stat(configured, &info) == 0 && info.st_uid == getuid();
}

} // namespace sre::app
