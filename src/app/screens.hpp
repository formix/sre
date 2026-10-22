#pragma once

#include "core/civil_war.hpp"
#include "core/empire.hpp"
#include "core/expenses.hpp"
#include "core/galaxy.hpp"
#include "core/population.hpp"
#include "core/production.hpp"
#include "store/galaxy_store.hpp"
#include "ui/console.hpp"

#include <span>

// The game's screens and reports, in the original's wording and order.
namespace sre::app
{

// "Empire Status" (1cf7). During a turn, "Turns Left" does not count the
// turn being played.
void show_status(ui::Console& console, const core::Empire& empire, const core::Galaxy& galaxy,
                 bool during_turn);

void show_production(ui::Console& console, const core::ProductionReport& report);
void show_population(ui::Console& console, const core::PopulationReport& report);
void show_civil_war(ui::Console& console, const core::CivilWarReport& report);
void show_army_losses(ui::Console& console, const core::ArmyLosses& losses);

// "List of Players/Scores".
void show_scores(ui::Console& console, std::span<const store::SlotEmpire> empires);

// "Food is in <word> demand" for a buy price (512e:0072).
ui::TextKey demand_word(i16 buy_price);

} // namespace sre::app
