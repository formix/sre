#pragma once

#include "core/empire.hpp"
#include "core/galaxy.hpp"
#include "core/rng.hpp"
#include "core/types.hpp"

// Expenses, turn step 11, and army effectiveness, turn step 26
// (docs/game/expenses.md).
namespace sre::core
{

// The yearly bill (5e47:0000) or what the player pays of it, line by line.
struct Bill
{
    i32 planets = 0;
    i32 loan = 0;
    i32 military = 0;
    i32 violence = 0;
    i32 effectiveness = 0;
    i32 donation = 0;

    [[nodiscard]] i32 total() const
    {
        return planets + loan + military + violence + effectiveness + donation;
    }
};

Bill compute_bill(const Empire& empire, const Galaxy& galaxy);

// "Pay everything automatically": each line in the bill's order, as far as
// the money goes.
Bill automatic_payment(const Bill& bill, i32 money);

// True when a line is paid less than asked ("Not paying for maintenance of
// your empire may lead to DISASTEROUS consequences!").
bool underpaid(const Bill& bill, const Bill& paid);

// Takes the payment from the money and applies its effects (5e47:03f6).
void pay_bill(Empire& empire, Galaxy& galaxy, const Bill& bill, const Bill& paid, Rng& rng);

// Turn step 26 (44e1:0000): the effectiveness change, or desertions when
// the military was underpaid.
struct ArmyLosses
{
    i32 soldiers = 0;
    i32 generals = 0;
    i32 fighters = 0;
    i32 heavy_cruisers = 0;
    i32 light_cruisers = 0;
    i32 defense_stations = 0;
    i32 carriers = 0;
};

ArmyLosses apply_army_shortfall(Empire& empire);

} // namespace sre::core
