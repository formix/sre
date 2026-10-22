#include "core/production.hpp"

#include <algorithm>

namespace sre::core
{

namespace
{

constexpr i32 research_cap = 100'000;

// rnd(k) of docs/game/production.md: 0..k-1.
i32 rnd(Rng& rng, i32 bound)
{
    return static_cast<i32>(rng.below(static_cast<u32>(bound)));
}

i32 count(const Empire& empire, PlanetType type)
{
    return empire.planets.count(type);
}

i32 production(const Empire& empire, PlanetType type)
{
    return empire.planets[type].current_production;
}

// Each income adds to money and to the taxable income (in thousands).
void earn(Empire& empire, i32& taxable, i32 amount)
{
    empire.money += amount;
    taxable += amount / 1000;
}

SupplyOutput produce_supply(Empire& empire, i32& taxable)
{
    const i32 points = count(empire, PlanetType::supply) * production(empire, PlanetType::supply);
    const SupplyAllocation& share = empire.supply;
    SupplyOutput out;
    out.soldiers = points * share.soldiers / 100;
    out.fighters = points * share.fighters / 130;
    out.defense_stations = points * share.defense_stations / 170;
    out.generals = points * share.generals / 700;
    out.carriers = points * share.carriers / 950;
    out.heavy_cruisers = points * share.heavy_cruisers / 1200;
    const i32 spent = (out.soldiers * 10 + out.fighters * 13 + out.defense_stations * 17 +
                       out.generals * 70 + out.carriers * 95 + out.heavy_cruisers * 120) /
                      10;
    out.credits = (points - spent) * 100;

    empire.soldiers += out.soldiers;
    empire.fighters += out.fighters;
    empire.defense_stations += out.defense_stations;
    empire.generals += out.generals;
    empire.carriers += out.carriers;
    empire.heavy_cruisers += out.heavy_cruisers;
    earn(empire, taxable, out.credits);
    return out;
}

} // namespace

i32 oil_price(std::span<const Empire> empires)
{
    i32 planets = 0;
    i32 petroleum = 0;
    for (const auto& empire : empires)
    {
        planets += empire.planets.total();
        petroleum += empire.planets.count(PlanetType::petroleum);
    }
    // RE-CHECK(logic): 48cb:1196 returns a fixed 1900 when the flag DS:3ee6
    // is 0; the flag was set in every sample [orig 48cb:1196]
    return std::clamp(300 * planets / (petroleum + 10), 700, 100'000);
}

// 4629:0000 and the light cruisers of 4629:0b58.
ProductionReport produce(Empire& empire, i32 petroleum_price, Rng& rng)
{
    ProductionReport report;
    i32 taxable = 0;

    if (count(empire, PlanetType::food) != 0)
    {
        const i32 grown = count(empire, PlanetType::food) * production(empire, PlanetType::food);
        // RE-CHECK(logic): which report line the original picks; the
        // pollution variant is assumed when pollution reduced the harvest
        report.food_cut_by_pollution = empire.pollution / 10 > 0;
        report.food = std::max(grown - empire.pollution / 10, 0);
        empire.food += report.food;
    }

    if (count(empire, PlanetType::ore) != 0)
    {
        i32 ore = count(empire, PlanetType::ore) * production(empire, PlanetType::ore);
        if (count(empire, PlanetType::ore) < 100)
        {
            for (i32 i = 0; i < count(empire, PlanetType::ore); ++i)
            {
                ore += rnd(rng, 100);
            }
        }
        report.has_ore = true;
        report.ore = std::max(ore, 0);
        earn(empire, taxable, report.ore);
    }

    if (count(empire, PlanetType::supply) != 0)
    {
        report.has_supply = true;
        report.supply = produce_supply(empire, taxable);
    }

    if (count(empire, PlanetType::tourism) != 0)
    {
        const i32 first = rnd(rng, 1000);
        const i32 second = rnd(rng, 1000);
        const i32 tourism = count(empire, PlanetType::tourism) *
                            (production(empire, PlanetType::tourism) + first - second -
                             empire.violence * 350 - empire.pollution / 10);
        report.has_tourism = true;
        report.tourism = std::max(tourism, 0);
        earn(empire, taxable, report.tourism);
    }

    if (count(empire, PlanetType::urban) != 0)
    {
        // RE-CHECK(width): the product is computed in 16 bits, so it wraps
        // above 32767 [orig 4629:0000]
        const i16 urban =
            wrap16(count(empire, PlanetType::urban) *
                   (production(empire, PlanetType::urban) - empire.violence * empire.violence));
        report.has_urban = true;
        report.urban = std::max<i32>(urban, 0);
        earn(empire, taxable, report.urban);
    }

    const i32 pollution_before = empire.pollution;
    if (count(empire, PlanetType::petroleum) != 0)
    {
        report.has_petroleum = true;
        report.petroleum = std::max(count(empire, PlanetType::petroleum) * petroleum_price, 0);
        earn(empire, taxable, report.petroleum);
        if (petroleum_price > 10'000)
        {
            taxable += report.petroleum / 3000;
        }
        empire.pollution += std::max(count(empire, PlanetType::petroleum), 0);
    }

    if (count(empire, PlanetType::anti_pollution) != 0)
    {
        const i32 cleaned = std::clamp(count(empire, PlanetType::anti_pollution) *
                                           production(empire, PlanetType::anti_pollution),
                                       0, empire.pollution);
        empire.pollution = std::max(empire.pollution - cleaned, 0);
    }
    report.pollution_change = empire.pollution - pollution_before;

    if (count(empire, PlanetType::research) != 0)
    {
        const i32 points = std::max(
            count(empire, PlanetType::research) * production(empire, PlanetType::research), 0);
        empire.research = std::min(empire.research + points, research_cap);
    }

    if (empire.population > 0)
    {
        // RE-CHECK(logic): trade-treaty taxes (rnd(16) x partner population
        // per Free Trade Agreement) wait for diplomacy [orig 4629:0000]
        const i32 taxes = empire.population * empire.tax_rate * 3 / (empire.violence + 1);
        report.taxes = std::max(taxes, 0);
        earn(empire, taxable, report.taxes);
    }

    empire.taxable_income = taxable;

    if (count(empire, PlanetType::research) > 0)
    {
        const i32 built =
            count(empire, PlanetType::research) * 10 / (empire.light_cruisers / 70 + 10);
        if (built > 0)
        {
            report.light_cruisers = built;
            empire.light_cruisers += built;
        }
    }
    return report;
}

void drift_production(Empire& empire)
{
    for (const auto type : all_planet_types)
    {
        PlanetGroup& group = empire.planets[type];
        const i32 gap =
            group.base_production >= 0 ? group.base_production - group.current_production : 0;
        if (gap >= 30 || gap <= -30)
        {
            group.current_production += gap / 30;
        }
        else if (group.base_production > group.current_production)
        {
            group.current_production += 1;
        }
        else if (group.base_production < group.current_production)
        {
            group.current_production -= 1;
        }
    }
}

} // namespace sre::core
