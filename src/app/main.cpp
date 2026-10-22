#include "app/galaxy_lock.hpp"
#include "app/paths.hpp"
#include "app/reset.hpp"
#include "app/session.hpp"
#include "app/version.hpp"
#include "store/galaxy_store.hpp"
#include "ui/console.hpp"
#include "ui/terminal.hpp"
#include "ui/text.hpp"

#include <charconv>
#include <chrono>
#include <iostream>
#include <optional>
#include <span>
#include <string>
#include <string_view>
#include <vector>

namespace
{

using namespace sre;

struct Command
{
    enum class Kind : u8
    {
        play,
        reset,
        help,
        version,
        invalid,
    };

    Kind kind = Kind::play;
    std::string galaxy;
    std::optional<u64> seed;
};

Command parse(std::span<const std::string_view> args)
{
    Command command;
    std::size_t i = 0;
    if (!args.empty() && args[0] == "reset")
    {
        command.kind = Command::Kind::reset;
        i = 1;
    }
    for (; i < args.size(); ++i)
    {
        const std::string_view arg = args[i];
        if (arg == "--help" || arg == "-h")
        {
            command.kind = Command::Kind::help;
        }
        else if (arg == "--version" || arg == "-V")
        {
            command.kind = Command::Kind::version;
        }
        else if (arg == "--seed" && command.kind == Command::Kind::reset && i + 1 < args.size())
        {
            const std::string_view value = args[++i];
            u64 seed = 0;
            const auto [end, error] =
                std::from_chars(value.data(), value.data() + value.size(), seed);
            if (error != std::errc{} || end != value.data() + value.size())
            {
                command.kind = Command::Kind::invalid;
            }
            command.seed = seed;
        }
        else if (!arg.starts_with("-") && command.galaxy.empty())
        {
            command.galaxy = std::string(arg);
        }
        else
        {
            command.kind = Command::Kind::invalid;
        }
    }
    return command;
}

i64 now_seconds()
{
    return std::chrono::duration_cast<std::chrono::seconds>(
               std::chrono::system_clock::now().time_since_epoch())
        .count();
}

// The galaxy to play: the one named, the only one, or the player's choice.
std::optional<std::string> choose_galaxy(ui::Console& console, const std::string& named)
{
    if (!named.empty())
    {
        return named;
    }
    const auto galaxies = app::existing_galaxies();
    if (galaxies.empty())
    {
        console.line("choose.none");
        return std::nullopt;
    }
    if (galaxies.size() == 1)
    {
        return galaxies.front();
    }
    console.title("choose.title");
    for (std::size_t i = 0; i < galaxies.size(); ++i)
    {
        console.line("choose.entry",
                     {ui::Value::number(static_cast<i64>(i + 1)), ui::Value::name(galaxies[i])});
    }
    const auto picked = console.ask_amount("choose.prompt", 1, static_cast<i64>(galaxies.size()));
    if (picked < 1)
    {
        return std::nullopt;
    }
    return galaxies.at(static_cast<std::size_t>(picked - 1));
}

std::error_code play(ui::Console& console, ui::Terminal& terminal, const std::string& named)
{
    const auto galaxy = choose_galaxy(console, named);
    if (!galaxy)
    {
        return {};
    }
    const auto path = app::galaxy_database(*galaxy);
    if (!std::filesystem::exists(path))
    {
        console.line("choose.unknown", {ui::Value::name(*galaxy)});
        return {};
    }
    const auto login = app::current_login();
    if (!login)
    {
        return login.error();
    }
    auto lock = app::GalaxyLock::acquire(app::galaxy_lock_file(*galaxy), login.value(), *galaxy,
                                         console, terminal);
    if (!lock)
    {
        return lock.error();
    }
    auto database = store::Database::open(path);
    if (!database)
    {
        return database.error();
    }
    if (const auto error = store::migrate(database.value()))
    {
        return error;
    }
    app::Session session(console, database.value(), login.value(), now_seconds());
    return session.run();
}

void print_help()
{
    std::cout << "Usage: sre [GALAXY]                 play (the only galaxy, or choose one)\n"
                 "       sre reset [GALAXY] [--seed N] create or wipe a galaxy (administrators)\n"
                 "       sre --version | --help\n"
                 "Galaxies live in $SRE_DATA_DIR (default /var/games/sre).\n";
}

} // namespace

int main(int argc, char** argv) // interop: the C++ entry point
{
    const std::vector<std::string_view> args(argv + 1, argv + argc);
    const Command command = parse(args);
    switch (command.kind)
    {
    case Command::Kind::help:
        print_help();
        return 0;
    case Command::Kind::version:
        std::cout << "sre " << app::version << " (text set: " << app::text_set << ")\n";
        return 0;
    case Command::Kind::invalid:
        print_help();
        return 2;
    case Command::Kind::play:
    case Command::Kind::reset:
        break;
    }

    ui::init_texts();
    std::error_code error;
    try
    {
        ui::Terminal terminal;
        ui::Console console(terminal);
        if (command.kind == Command::Kind::reset)
        {
            if (!app::may_reset_galaxies())
            {
                console.line("reset.not_allowed");
                return 1;
            }
            error = app::reset_galaxy(console, terminal,
                                      {.name = command.galaxy, .seed = command.seed});
        }
        else
        {
            error = play(console, terminal, command.galaxy);
        }
        console.write(std::string(ui::color::reset));
    }
    catch (const ui::QuitRequested&)
    {
        std::cout << ui::color::reset << '\n';
        return 0;
    }
    if (error == std::errc::resource_unavailable_try_again)
    {
        return 1; // the player chose not to wait for the galaxy
    }
    if (error)
    {
        std::cerr << "sre: " << error.message() << '\n';
        return 1;
    }
    return 0;
}
