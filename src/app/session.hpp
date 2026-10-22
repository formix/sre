#pragma once

#include "core/galaxy.hpp"
#include "core/rng.hpp"
#include "store/database.hpp"
#include "store/galaxy_store.hpp"
#include "ui/console.hpp"

#include <optional>
#include <string>
#include <system_error>
#include <vector>

namespace sre::app
{

// One player's visit to a galaxy, under its lock (docs/game/turn.md for
// the turn). The game is saved after every turn step, so a turn broken off
// (Ctrl+C, lost connection) resumes where it stopped.
class Session
{
public:
    Session(ui::Console& console, store::Database& database, std::string login, i64 now);

    std::error_code run();

private:
    std::error_code load();
    std::error_code run_maintenance();
    std::error_code save(bool all_empires);
    std::error_code create_empire();
    std::error_code galaxy_menu();
    std::error_code play();
    std::error_code play_turn();
    std::error_code finish_step(core::TurnStep step);
    void finish_turn(core::Empire& empire);

    void pay_expenses(core::Empire& empire);
    std::error_code food_market(core::Empire& empire);
    void feed_people(core::Empire& empire);

    core::Empire& player();
    [[nodiscard]] std::vector<core::Empire> all_empires() const;

    ui::Console* console = nullptr;
    store::Database* database = nullptr;
    std::string login;
    i64 now = 0;

    core::Galaxy galaxy;
    std::vector<store::SlotEmpire> empires;
    std::optional<std::size_t> player_index;
    core::Rng rng{0, 0};
    bool allowance_checked = false;
};

} // namespace sre::app
