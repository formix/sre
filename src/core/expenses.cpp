#include "core/expenses.hpp"

#include <algorithm>
#include <array>

namespace sre::core
{

namespace
{

constexpr i32 treasury_cap = 1'500'000'000;

// 800 * log8(v) for v = 0..7, as in the table at 5e47:03c6 (v = 1 gives 86).
constexpr std::array<i32, 8> log8_table = {0, 86, 266, 422, 533, 619, 689, 748};

i32 planet_cost_per_planet(i32 planets)
{
    i32 cost = -1400;
    i32 value = planets + 500;
    while (value >= 8)
    {
        cost += 800;
        value /= 8;
    }
    return cost + log8_table.at(static_cast<std::size_t>(value));
}

i8 clamp_percent(i32 value)
{
    return static_cast<i8>(std::clamp(value, 0, 100));
}

// The civil war that unpaid planets plan (5e47:03f6, planets line).
void plan_civil_war(Empire& empire, i32 bill, i32 paid, Rng& rng)
{
    const i32 shortfall = (bill - paid) / (bill / 1000 + 1); // per mille
    const i32 planets = empire.planets.total();
    const i32 size =
        (planets - 3 * empire.planets.count(PlanetType::government)) * shortfall / 2000;
    if (size <= 0)
    {
        return;
    }
    const i32 ratio = std::clamp(planets / size, 1, 10'000);
    TurnState& state = empire.turn_state;
    state.planned_civil_war = true;
    i32 total = 0;
    for (std::size_t i = 0; i < planet_type_count; ++i)
    {
        state.civil_war_plan.at(i) = empire.planets[all_planet_types.at(i)].count / ratio;
        total += state.civil_war_plan.at(i);
    }
    for (i32 attempt = 0; attempt < 100 && total < size; ++attempt)
    {
        const auto i = static_cast<std::size_t>(rng.below(planet_type_count));
        if (empire.planets[all_planet_types.at(i)].count > state.civil_war_plan.at(i))
        {
            state.civil_war_plan.at(i) += 1;
            total += 1;
        }
    }
}

} // namespace

// 5e47:0000.
Bill compute_bill(const Empire& empire, const Galaxy& galaxy)
{
    const i32 planets = empire.planets.total();
    Bill bill;
    if (galaxy.settings.inflation)
    {
        // Verified (issues #1, #3, #7, #11): planets x (turn + 1000).
        bill.planets = planets * (empire.turn + 1000);
    }
    else
    {
        bill.planets = planets * planet_cost_per_planet(planets);
    }
    bill.planets = std::max(bill.planets, 0);

    if (empire.bank < 0)
    {
        bill.loan = empire.loan_payment;
        if (bill.loan + empire.bank > 0)
        {
            bill.loan = -empire.bank;
        }
    }

    bill.military = empire.soldiers * 2 + empire.fighters * 4 + empire.heavy_cruisers * 12 +
                    empire.light_cruisers * 10 + empire.defense_stations * 5;

    bill.violence = (planets + empire.population * 2) * ((empire.violence + 1) / 2);

    // Verified (issue #11): the division by 100 comes first.
    const i32 upkeep = (empire.fighters * 30 + empire.soldiers * 15 + empire.generals * 75 +
                        empire.heavy_cruisers * 50 + empire.light_cruisers * 30) /
                           10 +
                       17;
    const i32 gap = std::min(100 - empire.army_effectiveness, 20);
    bill.effectiveness = upkeep / 100 * gap;

    bill.donation = galaxy.coordinator_treasury > treasury_cap
                        ? 0
                        : empire.taxable_income * galaxy.settings.galactic_tax_rate;
    return bill;
}

Bill automatic_payment(const Bill& bill, i32 money)
{
    // RE-CHECK(logic): what the original pays automatically when the money
    // does not cover the whole bill [orig 5e47:0b9f]
    i32 left = std::max(money, 0);
    const auto take = [&left](i32 amount)
    {
        const i32 paid = std::clamp(amount, 0, left);
        left -= paid;
        return paid;
    };
    Bill paid;
    paid.planets = take(bill.planets);
    paid.loan = take(bill.loan);
    paid.military = take(bill.military);
    paid.violence = take(bill.violence);
    paid.effectiveness = take(bill.effectiveness);
    paid.donation = take(bill.donation);
    return paid;
}

bool underpaid(const Bill& bill, const Bill& paid)
{
    return paid.planets < bill.planets || paid.loan < bill.loan || paid.military < bill.military ||
           paid.violence < bill.violence || paid.effectiveness < bill.effectiveness ||
           paid.donation < bill.donation;
}

void pay_bill(Empire& empire, Galaxy& galaxy, const Bill& bill, const Bill& paid, Rng& rng)
{
    empire.money -= paid.total();
    TurnState& state = empire.turn_state;

    if (paid.military < bill.military)
    {
        const i32 shortfall = (paid.military - bill.military) / (bill.military / 100 + 1);
        state.effectiveness_change = static_cast<i8>(std::max(shortfall, -128));
        state.effectiveness_after_pay =
            static_cast<i8>(std::clamp(empire.army_effectiveness + shortfall, -128, 127));
        state.army_shortfall = true;
    }

    // Verified (issue #11): 150 credits at 15 per point raised it by 10.
    i32 per_point = bill.effectiveness;
    if (empire.army_effectiveness < 100)
    {
        per_point /= std::min(100 - empire.army_effectiveness, 20);
    }
    i32 effectiveness_paid = std::min(paid.effectiveness, bill.effectiveness * 3 / 2);
    while (per_point > 0 && effectiveness_paid >= per_point)
    {
        empire.army_effectiveness = clamp_percent(empire.army_effectiveness + 1);
        effectiveness_paid -= per_point;
    }

    if (empire.violence > 0 && paid.violence >= bill.violence - bill.violence / 10)
    {
        empire.violence = static_cast<i16>(empire.violence - 1);
    }

    empire.bank += paid.loan;
    if (empire.bank >= 0)
    {
        empire.loan_payment = 0;
    }

    if (paid.planets < bill.planets)
    {
        plan_civil_war(empire, bill.planets, paid.planets, rng);
    }

    if (paid.donation > bill.donation)
    {
        i32 extra = (paid.donation - bill.donation) / (empire.taxable_income + 1);
        if (extra > 1000)
        {
            extra -= 1000; // as in the original
        }
        if (extra > 0)
        {
            empire.coordinator_favor += wrap16(extra);
        }
    }
    galaxy.coordinator_treasury += paid.donation / 1000;

    const i32 planets = empire.planets.total();
    if (planets > 0 && empire.taxable_income < 2'000'000)
    {
        empire.efficiency = (empire.taxable_income * 1000 - bill.total()) / planets;
    }
}

ArmyLosses apply_army_shortfall(Empire& empire)
{
    const TurnState& state = empire.turn_state;
    ArmyLosses losses;
    if (state.effectiveness_after_pay >= 0)
    {
        // Verified (issues #2, #10, #11).
        empire.army_effectiveness =
            clamp_percent(empire.army_effectiveness + state.effectiveness_change);
        return losses;
    }
    empire.army_effectiveness = 0;
    if (!state.army_shortfall)
    {
        return losses;
    }
    // RE-CHECK(formula): desertions are read from the code, not tested
    // [orig 44e1:0000]
    const i32 percent = std::clamp(-static_cast<i32>(state.effectiveness_after_pay), 0, 20);
    const auto lose = [percent](i32& units)
    {
        const i32 lost = units * percent / 100;
        units -= lost;
        return lost;
    };
    losses.soldiers = lose(empire.soldiers);
    losses.generals = lose(empire.generals);
    losses.fighters = lose(empire.fighters);
    losses.heavy_cruisers = lose(empire.heavy_cruisers);
    losses.light_cruisers = lose(empire.light_cruisers);
    losses.defense_stations = lose(empire.defense_stations);
    losses.carriers = lose(empire.carriers);
    return losses;
}

} // namespace sre::core
