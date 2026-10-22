#pragma once

#include "core/types.hpp"

#include <array>
#include <cstddef>

namespace sre::core
{

// Planet types in the original's order (`PETFROGUSA`, docs/formats/empire.md).
enum class PlanetType : u8
{
    petroleum,
    education,
    tourism,
    food,
    research,
    ore,
    government,
    urban,
    supply,
    anti_pollution,
};

inline constexpr std::size_t planet_type_count = 10;

inline constexpr std::array<PlanetType, planet_type_count> all_planet_types = {
    PlanetType::petroleum, PlanetType::education,     PlanetType::tourism,    PlanetType::food,
    PlanetType::research,  PlanetType::ore,           PlanetType::government, PlanetType::urban,
    PlanetType::supply,    PlanetType::anti_pollution};

// One planet type of an empire (Empire +0x02C, 12 bytes each).
struct PlanetGroup
{
    i32 count = 0;
    i32 base_production = 0;    // per planet, constant after a reset
    i32 current_production = 0; // per planet, drifts toward the base
};

class Planets
{
public:
    [[nodiscard]] PlanetGroup& operator[](PlanetType type)
    {
        return groups.at(static_cast<std::size_t>(type));
    }

    [[nodiscard]] const PlanetGroup& operator[](PlanetType type) const
    {
        return groups.at(static_cast<std::size_t>(type));
    }

    [[nodiscard]] i32 count(PlanetType type) const
    {
        return (*this)[type].count;
    }

    // Planets of all types (1c59:004b).
    [[nodiscard]] i32 total() const
    {
        i32 sum = 0;
        for (const auto& group : groups)
        {
            sum += group.count;
        }
        return sum;
    }

private:
    std::array<PlanetGroup, planet_type_count> groups{};
};

} // namespace sre::core
